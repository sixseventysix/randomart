use randomart::{
    op::Op,
    pcfg::OpGenerator,
    pixel::positions,
    seed::derive_seeds,
    subtree::{DependsOn, depends_on},
};
use rayon::prelude::*;

mod common;

const SIZE: u32 = 64;
const DEPTHS: [u32; 5] = [8, 10, 12, 14, 16];
const SEEDS_PER_DEPTH: usize = 40;
const BUCKETS: [f32; 10] = [0.0, 1.0 / 4096.0, 0.5, 1.0, 2.0, 4.0, 8.0, 16.0, 64.0, 4096.0];
const OPS: [Op; 3] = [Op::Sin, Op::Cos, Op::Exp];

#[derive(Default, Clone)]
struct Samples {
    args: [Vec<f32>; 3],
}

const THRESHOLDS: [f32; 6] = [2.0, 4.0, 8.0, 16.0, 64.0, 4096.0];
const SIMD: usize = 32;

#[derive(Default, Clone)]
struct Stats {
    gpu: Samples,
    cpu: Samples,
    per_pixel: Vec<u32>,
    groups: u64,
    divergent_groups: [u64; 6],
    pixels: u64,
    pixels_out: [u64; 6],
}

fn out_of_range(v: f32, threshold: f32) -> bool {
    v.is_nan() || v.abs() >= threshold
}

fn slot(op: Op) -> Option<usize> {
    OPS.iter().position(|&o| o == op)
}

fn evaluate(ops: &[Op], on_gpu: &[bool], x: f32, y: f32, stats: &mut Stats, calls: &mut u32, trace: &mut Vec<f32>) -> f32 {
    let mut stack: Vec<f32> = Vec::with_capacity(64);
    for (index, &op) in ops.iter().enumerate().rev() {
        if let Some(s) = slot(op) {
            let a = *stack.last().unwrap();
            if on_gpu[index] {
                stats.gpu.args[s].push(a);
                trace.push(a);
                *calls += 1;
            } else {
                stats.cpu.args[s].push(a);
            }
        }
        common::apply(op, &mut stack, x, y);
    }
    stack[0]
}

fn tree_stats(text: &str, depth: u32) -> Stats {
    let channels = derive_seeds(text).map(|seed| OpGenerator::new(seed, depth).collect::<Vec<Op>>());
    let on_gpu = channels.each_ref().map(|ops| depends_on(ops).iter().map(|&(d, _)| d == DependsOn::XY).collect::<Vec<_>>());
    let (xs, ys) = (positions(SIZE), positions(SIZE));
    let mut stats = Stats::default();
    let mut traces: Vec<Vec<f32>> = Vec::new();
    for &y in &ys {
        for &x in &xs {
            let mut calls = 0;
            let mut trace = Vec::new();
            for (ops, on_gpu) in channels.iter().zip(&on_gpu) {
                evaluate(ops, on_gpu, x, y, &mut stats, &mut calls, &mut trace);
            }
            stats.per_pixel.push(calls);
            traces.push(trace);
        }
    }
    let calls = traces[0].len();
    stats.pixels = traces.len() as u64;
    for (t, &threshold) in THRESHOLDS.iter().enumerate() {
        stats.pixels_out[t] = traces.iter().filter(|trace| trace.iter().any(|&v| out_of_range(v, threshold))).count() as u64;
        for group in traces.chunks(SIMD) {
            for call in 0..calls {
                if group.iter().any(|trace| out_of_range(trace[call], threshold)) {
                    stats.divergent_groups[t] += 1;
                }
            }
        }
    }
    stats.groups = (traces.len() / SIMD * calls) as u64;
    stats
}

fn merge(mut a: Stats, b: Stats) -> Stats {
    for s in 0..3 {
        a.gpu.args[s].extend(&b.gpu.args[s]);
        a.cpu.args[s].extend(&b.cpu.args[s]);
    }
    a.per_pixel.extend(b.per_pixel);
    a.groups += b.groups;
    a.pixels += b.pixels;
    for t in 0..THRESHOLDS.len() {
        a.divergent_groups[t] += b.divergent_groups[t];
        a.pixels_out[t] += b.pixels_out[t];
    }
    a
}

fn percentile(sorted: &[f32], p: f64) -> f32 {
    sorted[((sorted.len() - 1) as f64 * p).round() as usize]
}

fn report(label: &str, samples: &Samples) {
    println!("\n{label}");
    println!(
        "{:5} {:>12} {:>9} {:>9} {:>9} {:>9} {:>10} {:>10}",
        "op", "calls", "p50", "p99", "p99.9", "p99.99", "max", "non-finite"
    );
    for (s, op) in OPS.iter().enumerate() {
        let finite: Vec<f32> = samples.args[s].iter().copied().filter(|v| v.is_finite()).map(f32::abs).collect();
        let non_finite = samples.args[s].len() - finite.len();
        let mut sorted = finite;
        sorted.sort_unstable_by(f32::total_cmp);
        if sorted.is_empty() {
            continue;
        }
        println!(
            "{:5} {:>12} {:>9.3} {:>9.3} {:>9.3} {:>9.3} {:>10.3e} {:>10}",
            format!("{op:?}"),
            samples.args[s].len(),
            percentile(&sorted, 0.5),
            percentile(&sorted, 0.99),
            percentile(&sorted, 0.999),
            percentile(&sorted, 0.9999),
            sorted[sorted.len() - 1],
            non_finite
        );
        let total = samples.args[s].len() as f64;
        let mut line = String::from("      |x| in ");
        for (i, lo) in BUCKETS.iter().enumerate() {
            let hi = BUCKETS.get(i + 1).copied().unwrap_or(f32::INFINITY);
            let n = sorted.iter().filter(|&&v| v >= *lo && v < hi).count();
            line += &format!("[{lo}, {hi}): {:.4}%  ", 100.0 * n as f64 / total);
        }
        println!("{line}");
    }
}

fn main() {
    let mut texts: Vec<(String, u32)> = vec![("hello world".into(), 8), ("randomart".into(), 12), ("colour".into(), 16)];
    for &depth in &DEPTHS {
        for i in 0..SEEDS_PER_DEPTH {
            texts.push((format!("seed {depth} {i}"), depth));
        }
    }
    let stats = texts.par_iter().map(|(text, depth)| tree_stats(text, *depth)).reduce(Stats::default, merge);
    println!("{} trees at {SIZE}x{SIZE}, depths {DEPTHS:?}", texts.len());
    report("evaluated on the GPU (depend on x and y)", &stats.gpu);
    report("precomputed on the CPU (constant, x-only or y-only)", &stats.cpu);
    let mut calls = stats.per_pixel.clone();
    calls.sort_unstable();
    let mean = calls.iter().map(|&c| c as f64).sum::<f64>() / calls.len() as f64;
    println!(
        "\nGPU transcendental calls per pixel: mean {mean:.1}, p50 {}, p99 {}, max {}",
        calls[calls.len() / 2],
        calls[(calls.len() - 1) * 99 / 100],
        calls[calls.len() - 1]
    );
    println!("\nhot range |x| < T (inf/NaN count as outside):");
    println!("{:>8} {:>26} {:>28}", "T", "32-lane groups with a lane out", "pixels with any call out");
    for (t, threshold) in THRESHOLDS.iter().enumerate() {
        println!(
            "{threshold:>8} {:>25.3}% {:>27.2}%",
            100.0 * stats.divergent_groups[t] as f64 / stats.groups as f64,
            100.0 * stats.pixels_out[t] as f64 / stats.pixels as f64
        );
    }
}
