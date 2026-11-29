#![cfg(target_os = "macos")]

use metal::gpu::Compute;

const HEADER: &str = "#include <metal_stdlib>\nusing namespace metal;\n#pragma clang fp contract(off)\n";

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 32) as u32
    }

    fn unit(&mut self) -> f32 {
        f32::from_bits(0x3f80_0000 | (self.next() >> 9))
    }
}

fn subnormal(v: f32) -> bool {
    v != 0.0 && v.abs() < f32::MIN_POSITIVE
}

fn run(body: &str, inputs: &[u32], arity: usize) -> Vec<u32> {
    let source = format!(
        "{HEADER}kernel void k(device const uint* in [[buffer(0)]], device uint* out [[buffer(1)]], uint i [[thread_position_in_grid]]) {{
    device const uint* a = in + i * {arity};
    {body}
}}"
    );
    let n = inputs.len() / arity;
    Compute::new(&source, "k").unwrap().run::<u32, u32>(&[inputs], n, (n, 1)).unwrap().0
}

fn fma_triples() -> Vec<u32> {
    let mut rng = Rng(0x2545_f491_4f6c_dd1d);
    let mut triples = Vec::new();
    for _ in 0..1 << 20 {
        triples.extend([rng.next(), rng.next(), rng.next()]);
    }
    for _ in 0..1 << 20 {
        let (a, b) = (rng.unit(), rng.unit());
        let c = -(a * b) + f32::from_bits(rng.next() & 0x807f_ffff | 0x3300_0000);
        triples.extend([a.to_bits(), b.to_bits(), c.to_bits()]);
    }
    triples
}

#[test]
fn fma_is_correctly_rounded() {
    let triples = fma_triples();
    let got = run("out[i] = as_type<uint>(fma(as_type<float>(a[0]), as_type<float>(a[1]), as_type<float>(a[2])));", &triples, 3);
    let (mut checked, mut wrong, mut flushed) = (0, 0, 0);
    for (t, &got) in triples.chunks_exact(3).zip(&got) {
        let [a, b, c] = [t[0], t[1], t[2]].map(f32::from_bits);
        let expected = a.mul_add(b, c);
        if [a, b, c, expected].iter().any(|&v| subnormal(v)) {
            flushed += (got != expected.to_bits()) as usize;
            continue;
        }
        checked += 1;
        if got != expected.to_bits() && !(expected.is_nan() && f32::from_bits(got).is_nan()) {
            wrong += 1;
            if wrong <= 5 {
                println!("fma({a:e}, {b:e}, {c:e}): expected {:#010x}, got {got:#010x}", expected.to_bits());
            }
        }
    }
    println!("fma: {checked} normal triples checked, {wrong} wrong; {flushed} subnormal triples differ");
    assert_eq!(wrong, 0);
}

#[test]
fn subnormal_handling_per_operation() {
    let inputs: Vec<u32> = [0x0000_0001, 0x0040_0000, 0x807f_ffff, 0x0000_1234].to_vec();
    let ops = [
        ("register round trip", "as_type<float>(a[0])"),
        ("select", "a[0] != 0 ? as_type<float>(a[0]) : 1.0f"),
        ("negate", "-as_type<float>(a[0])"),
        ("fabs", "fabs(as_type<float>(a[0]))"),
        ("copysign", "copysign(as_type<float>(a[0]), -1.0f)"),
        ("x * 1", "as_type<float>(a[0]) * 1.0f"),
        ("x + 0", "as_type<float>(a[0]) + 0.0f"),
        ("fma(x, 1, 0)", "fma(as_type<float>(a[0]), 1.0f, 0.0f)"),
        ("x * 2^24 (subnormal input)", "as_type<float>(a[0]) * 16777216.0f"),
        ("2^-100 * 2^-30 (subnormal output)", "as_type<float>(a[0] | 0x0d800000u) * as_type<float>(0x30800000u)"),
    ];
    let mut kept = Vec::new();
    for (name, expr) in ops {
        let got = run(&format!("out[i] = as_type<uint>({expr});"), &inputs, 1);
        let expected: Vec<u32> = inputs
            .iter()
            .map(|&bits| {
                let x = f32::from_bits(bits);
                match name {
                    "negate" => (-x).to_bits(),
                    "fabs" => x.abs().to_bits(),
                    "copysign" => x.copysign(-1.0).to_bits(),
                    "x * 2^24 (subnormal input)" => (x * 16777216.0).to_bits(),
                    "2^-100 * 2^-30 (subnormal output)" => (f32::from_bits(bits | 0x0d80_0000) * f32::from_bits(0x3080_0000)).to_bits(),
                    _ => bits,
                }
            })
            .collect();
        let ok = got == expected;
        println!("{name:36} {}", if ok { "preserved" } else { "FLUSHED" });
        if ok {
            kept.push(name);
        }
    }
    assert!(kept.contains(&"register round trip") && kept.contains(&"select"));
}

#[test]
fn integer_multiplies_are_exact() {
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    let inputs: Vec<u32> = (0..1 << 20).map(|_| rng.next()).collect();
    let got = run(
        "uint x = a[0], y = a[1], z = a[2], w = a[3];
    ulong p = ulong(x) << 32 | y, q = ulong(z) << 32 | w;
    ulong lo = p * q, hi = mulhi(p, q);
    out[i] = mulhi(x, y) ^ uint(lo) ^ uint(lo >> 32) * 3u ^ uint(hi) * 5u ^ uint(hi >> 32) * 7u;",
        &inputs,
        4,
    );
    for (q, &got) in inputs.chunks_exact(4).zip(&got) {
        let (x, y, z, w) = (q[0], q[1], q[2], q[3]);
        let mulhi32 = ((x as u64 * y as u64) >> 32) as u32;
        let p = (x as u64) << 32 | y as u64;
        let r = (z as u64) << 32 | w as u64;
        let full = p as u128 * r as u128;
        let (lo, hi) = (full as u64, (full >> 64) as u64);
        let expected = mulhi32 ^ lo as u32 ^ ((lo >> 32) as u32).wrapping_mul(3) ^ (hi as u32).wrapping_mul(5) ^ ((hi >> 32) as u32).wrapping_mul(7);
        assert_eq!(got, expected, "inputs {x:#x} {y:#x} {z:#x} {w:#x}");
    }
}
