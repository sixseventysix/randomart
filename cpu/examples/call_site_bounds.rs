use randomart::{
    op::Op,
    pcfg::OpGenerator,
    pixel::positions,
    seed::derive_seeds,
    subtree::{DependsOn, depends_on},
};
use rayon::prelude::*;
use std::f64::consts::{FRAC_PI_2, PI};

mod common;

const SIZE: u32 = 256;
const SIMD: usize = 32;
const DEPTHS: [u32; 5] = [8, 10, 12, 14, 16];
const SEEDS_PER_DEPTH: usize = 40;
const BOUNDS: [f64; 6] = [1.0, 4.0, 8.0, 16.0, 64.0, 4096.0];
const THRESHOLDS: [f32; 2] = [8.0, 16.0];
const SAMPLE_ROWS: [usize; 2] = [4, 16];
const GENERAL: f64 = 48.0;
const LEAN: [f64; 4] = [15.0, 20.0, 25.0, 30.0];

#[derive(Clone, Copy, Debug)]
struct Interval {
    lo: f64,
    hi: f64,
}

const FULL: Interval = Interval { lo: f64::NEG_INFINITY, hi: f64::INFINITY };

impl Interval {
    fn new(lo: f64, hi: f64) -> Self {
        if lo.is_nan() || hi.is_nan() || lo.abs().max(hi.abs()) > f32::MAX as f64 / 2.0 {
            return FULL;
        }
        let pad = lo.abs().max(hi.abs()) * 1e-5 + 1e-38;
        Interval { lo: lo - pad, hi: hi + pad }
    }

    fn of(values: &[f64]) -> Self {
        let lo = values.iter().copied().fold(f64::INFINITY, f64::min);
        let hi = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        if values.iter().any(|v| v.is_nan()) { FULL } else { Interval::new(lo, hi) }
    }

    fn bounded(self) -> bool {
        self.lo.is_finite() && self.hi.is_finite()
    }

    fn magnitude(self) -> f64 {
        if self.bounded() { self.lo.abs().max(self.hi.abs()) } else { f64::INFINITY }
    }

    fn contains(self, v: f32) -> bool {
        let v = v as f64;
        if v.is_nan() { !self.bounded() } else { v >= self.lo && v <= self.hi }
    }

    fn straddles(self, eps: f64) -> bool {
        self.lo <= eps && self.hi >= -eps
    }
}

fn mul(a: Interval, b: Interval) -> Interval {
    if !a.bounded() || !b.bounded() {
        return FULL;
    }
    let p = [a.lo * b.lo, a.lo * b.hi, a.hi * b.lo, a.hi * b.hi];
    Interval::of(&p)
}

fn div(a: Interval, b: Interval) -> Interval {
    if !a.bounded() || !b.bounded() || b.straddles(0.0) {
        return FULL;
    }
    Interval::of(&[a.lo / b.lo, a.lo / b.hi, a.hi / b.lo, a.hi / b.hi])
}

fn sin_interval(a: Interval, shift: f64) -> Interval {
    if !a.bounded() {
        return FULL;
    }
    if a.hi - a.lo >= 2.0 * PI {
        return Interval::new(-1.0, 1.0);
    }
    let (lo, hi) = (a.lo + shift, a.hi + shift);
    let hits = |point: f64| {
        let k = ((lo - point) / (2.0 * PI)).ceil();
        point + 2.0 * PI * k <= hi
    };
    let mut out = [lo.sin().min(hi.sin()), lo.sin().max(hi.sin())];
    if hits(FRAC_PI_2) {
        out[1] = 1.0;
    }
    if hits(-FRAC_PI_2) {
        out[0] = -1.0;
    }
    Interval::new(out[0], out[1])
}

fn propagate(op: Op, args: &[Interval]) -> Interval {
    let eps = 1e-6f32 as f64;
    match op {
        Op::X | Op::Y => Interval::new(-1.0, 1.0),
        Op::Const(v) => Interval::new(v as f64, v as f64),
        Op::Sqrt => {
            let a = args[0];
            if !a.bounded() { FULL } else { Interval::new(a.lo.max(0.0).sqrt(), a.hi.max(0.0).sqrt()) }
        }
        Op::Sin => sin_interval(args[0], 0.0),
        Op::Cos => sin_interval(args[0], FRAC_PI_2),
        Op::Exp => {
            let a = args[0];
            if !a.bounded() || a.hi > 88.0 { FULL } else { Interval::new(a.lo.exp(), a.hi.exp()) }
        }
        Op::Add => {
            let (a, b) = (args[0], args[1]);
            if !a.bounded() || !b.bounded() { FULL } else { Interval::new((a.lo + b.lo) / 2.0, (a.hi + b.hi) / 2.0) }
        }
        Op::Mult => mul(args[0], args[1]),
        Op::Div => {
            let (a, b) = (args[0], args[1]);
            if !a.bounded() || !b.bounded() {
                FULL
            } else if b.straddles(eps) {
                let m = a.magnitude() / eps;
                Interval::new(-m, m)
            } else {
                div(a, b)
            }
        }
        Op::Mix => {
            let (a, b, c, d) = (args[0], args[1], args[2], args[3]);
            let num = mul(a, c);
            let num2 = mul(b, d);
            if !num.bounded() || !num2.bounded() || !a.bounded() || !b.bounded() {
                return FULL;
            }
            let num = Interval::new(num.lo + num2.lo, num.hi + num2.hi);
            div(num, Interval::new(a.lo + b.lo + eps, a.hi + b.hi + eps))
        }
    }
}

struct Site {
    interval: Interval,
    violations: u64,
    group_out: Vec<[bool; 2]>,
}

#[derive(Default)]
struct Totals {
    sites: u64,
    violations: u64,
    proven: [u64; 6],
    unbounded: u64,
    cost_static_lean: [[f64; 4]; 2],
    cost_static_general: [[f64; 4]; 2],
    cost_oracle: [[f64; 4]; 2],
    cost_sampled: [[[f64; 4]; 2]; 2],
    oracle_general_sites: [[u64; 4]; 2],
    sample_error: [[f64; 2]; 2],
    unproven: [u64; 2],
}

fn is_transcendental(op: Op) -> bool {
    matches!(op, Op::Sin | Op::Cos | Op::Exp)
}

fn analyse(text: &str, depth: u32) -> Totals {
    let channels = derive_seeds(text).map(|seed| OpGenerator::new(seed, depth).collect::<Vec<Op>>());
    let (xs, ys) = (positions(SIZE), positions(SIZE));
    let groups_per_row = SIZE as usize / SIMD;
    let mut totals = Totals::default();

    for ops in &channels {
        let on_gpu: Vec<bool> = depends_on(ops).iter().map(|&(d, _)| d == DependsOn::XY).collect();
        let mut node_range: Vec<(f64, f64, bool)> = vec![(f64::INFINITY, f64::NEG_INFINITY, false); ops.len()];
        let mut sites: Vec<(usize, Site)> = ops
            .iter()
            .enumerate()
            .filter(|&(i, &op)| on_gpu[i] && is_transcendental(op))
            .map(|(i, _)| (i, Site { interval: FULL, violations: 0, group_out: vec![[false; 2]; groups_per_row * SIZE as usize] }))
            .collect();
        let mut site_index = vec![usize::MAX; ops.len()];
        for (s, (i, _)) in sites.iter().enumerate() {
            site_index[*i] = s;
        }
        let mut args_at: Vec<Vec<f32>> = vec![Vec::new(); sites.len()];

        for (row, &y) in ys.iter().enumerate() {
            for (col, &x) in xs.iter().enumerate() {
                let mut stack = Vec::with_capacity(64);
                for (index, &op) in ops.iter().enumerate().rev() {
                    if on_gpu[index] && is_transcendental(op) {
                        let s = site_index[index];
                        let a = *stack.last().unwrap();
                        args_at[s].push(a);
                        let group = row * groups_per_row + col / SIMD;
                        for (t, &threshold) in THRESHOLDS.iter().enumerate() {
                            if a.is_nan() || a.abs() >= threshold {
                                sites[s].1.group_out[group][t] = true;
                            }
                        }
                    }
                    let value = common::apply(op, &mut stack, x, y);
                    if !on_gpu[index] {
                        let range = &mut node_range[index];
                        let v = value as f64;
                        *range = (range.0.min(v), range.1.max(v), range.2 || v.is_nan());
                    }
                }
            }
        }

        let mut stack: Vec<Interval> = Vec::new();
        for (index, &op) in ops.iter().enumerate().rev() {
            let args: Vec<Interval> = (0..op.arity()).map(|_| stack.pop().unwrap()).collect();
            if on_gpu[index] && is_transcendental(op) {
                sites[site_index[index]].1.interval = args[0];
            }
            let (lo, hi, nan) = node_range[index];
            let interval = if on_gpu[index] { propagate(op, &args) } else if nan { FULL } else { Interval::new(lo, hi) };
            stack.push(interval);
        }

        for (s, (_, site)) in sites.iter_mut().enumerate() {
            site.violations = args_at[s].iter().filter(|&&a| !site.interval.contains(a)).count() as u64;
            totals.sites += 1;
            totals.violations += site.violations;
            let m = site.interval.magnitude();
            for (b, &bound) in BOUNDS.iter().enumerate() {
                if m <= bound {
                    totals.proven[b] += 1;
                }
            }
            if !site.interval.bounded() {
                totals.unbounded += 1;
            }
            for (t, &threshold) in THRESHOLDS.iter().enumerate() {
                if m < threshold as f64 {
                    continue;
                }
                totals.unproven[t] += 1;
                let rate = |rows: &mut dyn Iterator<Item = usize>| {
                    let (mut out, mut n) = (0, 0);
                    for row in rows {
                        for g in 0..groups_per_row {
                            n += 1;
                            out += site.group_out[row * groups_per_row + g][t] as u64;
                        }
                    }
                    out as f64 / n as f64
                };
                let truth = rate(&mut (0..SIZE as usize));
                let sampled: Vec<f64> = SAMPLE_ROWS
                    .iter()
                    .map(|&n| rate(&mut (0..n).map(|i| (2 * i + 1) * SIZE as usize / (2 * n))))
                    .collect();
                for (r, &est) in sampled.iter().enumerate() {
                    totals.sample_error[t][r] += (est - truth).abs();
                }
                for (l, &lean) in LEAN.iter().enumerate() {
                    let lean_cost = lean + truth * GENERAL;
                    totals.cost_static_lean[t][l] += lean_cost;
                    totals.cost_static_general[t][l] += GENERAL;
                    totals.cost_oracle[t][l] += lean_cost.min(GENERAL);
                    if lean_cost > GENERAL {
                        totals.oracle_general_sites[t][l] += 1;
                    }
                    for (r, &est) in sampled.iter().enumerate() {
                        let choose_lean = lean + est * GENERAL < GENERAL;
                        totals.cost_sampled[t][r][l] += if choose_lean { lean_cost } else { GENERAL };
                    }
                }
            }
        }
    }
    totals
}

fn merge(mut a: Totals, b: Totals) -> Totals {
    a.sites += b.sites;
    a.violations += b.violations;
    a.unbounded += b.unbounded;
    for i in 0..BOUNDS.len() {
        a.proven[i] += b.proven[i];
    }
    for t in 0..2 {
        a.unproven[t] += b.unproven[t];
        for r in 0..2 {
            a.sample_error[t][r] += b.sample_error[t][r];
        }
        for l in 0..LEAN.len() {
            a.cost_static_lean[t][l] += b.cost_static_lean[t][l];
            a.cost_static_general[t][l] += b.cost_static_general[t][l];
            a.cost_oracle[t][l] += b.cost_oracle[t][l];
            a.oracle_general_sites[t][l] += b.oracle_general_sites[t][l];
            for r in 0..2 {
                a.cost_sampled[t][r][l] += b.cost_sampled[t][r][l];
            }
        }
    }
    a
}

fn main() {
    let mut texts: Vec<(String, u32)> = vec![("hello world".into(), 8), ("randomart".into(), 12), ("colour".into(), 16)];
    for &depth in &DEPTHS {
        for i in 0..SEEDS_PER_DEPTH {
            texts.push((format!("seed {depth} {i}"), depth));
        }
    }
    let t = texts.par_iter().map(|(text, depth)| analyse(text, *depth)).reduce(Totals::default, merge);
    println!("{} trees at {SIZE}x{SIZE}: {} GPU sin/cos/exp call sites", texts.len(), t.sites);
    println!("interval violations (argument outside its proven interval): {}", t.violations);
    println!("\nshare of call sites (= share of GPU calls) with a proven bound:");
    for (b, bound) in BOUNDS.iter().enumerate() {
        println!("  |x| <= {bound:>6}: {:.1}%", 100.0 * t.proven[b] as f64 / t.sites as f64);
    }
    println!("  unbounded: {:.1}%", 100.0 * t.unbounded as f64 / t.sites as f64);

    for (ti, threshold) in THRESHOLDS.iter().enumerate() {
        println!("\nunproven sites for hot range |x| < {threshold}: {} ({:.1}%)", t.unproven[ti], 100.0 * t.unproven[ti] as f64 / t.sites as f64);
        for (r, rows) in SAMPLE_ROWS.iter().enumerate() {
            println!("  mean |sampled - true| group-out rate with {rows} rows: {:.4}", t.sample_error[ti][r] / t.unproven[ti] as f64);
        }
        println!("  {:>6} {:>11} {:>13} {:>8} {:>11} {:>11} {:>20}", "lean", "static lean", "static general", "oracle", "sample 4", "sample 16", "sites oracle→general");
        for (l, lean) in LEAN.iter().enumerate() {
            let base = t.cost_static_lean[ti][l];
            println!(
                "  {lean:>6} {:>11.4} {:>13.4} {:>8.4} {:>11.4} {:>11.4} {:>19.2}%",
                1.0,
                t.cost_static_general[ti][l] / base,
                t.cost_oracle[ti][l] / base,
                t.cost_sampled[ti][0][l] / base,
                t.cost_sampled[ti][1][l] / base,
                100.0 * t.oracle_general_sites[ti][l] as f64 / t.unproven[ti] as f64
            );
        }
    }
}
