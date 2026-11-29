use cpu::ftz::disable_ftz;
use rayon::prelude::*;

unsafe extern "C" {
    fn cr_sinf_row(values: *mut f32, n: usize);
    fn cr_cosf_row(values: *mut f32, n: usize);
    fn cr_expf_row(values: *mut f32, n: usize);
}

pub fn core_math_sinf_row(values: &mut [f32]) {
    unsafe { cr_sinf_row(values.as_mut_ptr(), values.len()) }
}

pub fn core_math_cosf_row(values: &mut [f32]) {
    unsafe { cr_cosf_row(values.as_mut_ptr(), values.len()) }
}

pub fn core_math_expf_row(values: &mut [f32]) {
    unsafe { cr_expf_row(values.as_mut_ptr(), values.len()) }
}

const BLOCK: usize = 4096;
const SCATTER: u32 = 0x9e37_79b1;

pub struct Report {
    pub count: u64,
    pub flagged: u64,
    pub flagged_inputs: Vec<u32>,
    pub examples: Vec<[u32; 3]>,
}

fn fill(values: &mut [f32], block: usize) {
    let start = block * values.len();
    for (i, v) in values.iter_mut().enumerate() {
        *v = f32::from_bits(((start + i) as u32).wrapping_mul(SCATTER));
    }
}

fn same(a: f32, b: f32) -> bool {
    a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
}

pub fn compare(candidate: impl Fn(f32) -> f32 + Sync, reference: fn(&mut [f32])) -> Report {
    compare_rows(|values: &mut [f32]| values.iter_mut().for_each(|v| *v = candidate(*v)), reference, BLOCK)
}

pub fn compare_rows(candidate: impl Fn(&mut [f32]) + Sync, reference: fn(&mut [f32]), block_len: usize) -> Report {
    rayon::broadcast(|_| disable_ftz());
    (0..(1usize << 32) / block_len)
        .into_par_iter()
        .map_init(
            || (vec![0.0; block_len], vec![0.0; block_len], vec![0.0; block_len]),
            |(input, expected, got), block| {
                fill(input, block);
                expected.copy_from_slice(input);
                reference(expected);
                got.copy_from_slice(input);
                candidate(got);
                let mut report = Report { count: 0, flagged: 0, flagged_inputs: Vec::new(), examples: Vec::new() };
                for ((&x, &expected), &got) in input.iter().zip(expected.iter()).zip(got.iter()) {
                    if got.is_nan() && !expected.is_nan() {
                        report.flagged += 1;
                        report.flagged_inputs.push(x.to_bits());
                    } else if !same(expected, got) {
                        report.count += 1;
                        if report.examples.len() < 5 {
                            report.examples.push([x.to_bits(), expected.to_bits(), got.to_bits()]);
                        }
                    }
                }
                report
            },
        )
        .reduce(
            || Report { count: 0, flagged: 0, flagged_inputs: Vec::new(), examples: Vec::new() },
            |mut a, b| {
                a.count += b.count;
                a.flagged += b.flagged;
                a.flagged_inputs.extend(b.flagged_inputs);
                a.examples.extend(b.examples);
                a.examples.truncate(5);
                a
            },
        )
}

pub fn print(report: &Report) {
    println!("{} mismatches, {} flagged", report.count, report.flagged);
    for [x, expected, got] in &report.examples {
        println!("  x = {x:#010x} ({:e}): expected {expected:#010x}, got {got:#010x}", f32::from_bits(*x));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_matches(candidate: impl Fn(f32) -> f32 + Sync, reference: fn(&mut [f32])) {
        let report = compare(candidate, reference);
        print(&report);
        assert_eq!((report.count, report.flagged), (0, 0));
    }

    #[test]
    #[ignore]
    fn sinf_matches_core_math() {
        assert_matches(math::sinf, core_math_sinf_row);
    }

    #[test]
    #[ignore]
    fn cosf_matches_core_math() {
        assert_matches(math::cosf, core_math_cosf_row);
    }

    #[test]
    #[ignore]
    fn expf_matches_core_math() {
        assert_matches(math::expf, core_math_expf_row);
    }

    #[test]
    #[ignore]
    fn std_sin_is_not_correctly_rounded() {
        let report = compare(f32::sin, core_math_sinf_row);
        print(&report);
        assert!(report.count > 0);
    }
}

#[cfg(all(test, target_os = "macos"))]
mod gpu {
    use super::*;
    use metal::unary::Unary;

    const GPU_BLOCK: usize = 1 << 20;

    fn gpu(candidate: &str) -> impl Fn(&mut [f32]) + Sync {
        let unary = Unary::new(candidate).unwrap();
        move |values: &mut [f32]| {
            unary.eval(values).unwrap();
        }
    }

    fn gpu_report(candidate: &str, reference: fn(&mut [f32])) -> Report {
        let report = compare_rows(gpu(candidate), reference, GPU_BLOCK);
        print(&report);
        report
    }

    #[test]
    #[ignore]
    fn gpu_identity_preserves_every_input() {
        assert_eq!(gpu_report("float candidate(float x) { return x; }", |_| {}).count, 0);
    }

    #[test]
    #[ignore]
    fn metal_precise_sin_is_not_correctly_rounded() {
        assert!(gpu_report("float candidate(float x) { return precise::sin(x); }", core_math_sinf_row).count > 0);
    }

    #[test]
    #[ignore]
    fn metal_precise_cos_is_not_correctly_rounded() {
        assert!(gpu_report("float candidate(float x) { return precise::cos(x); }", core_math_cosf_row).count > 0);
    }

    #[test]
    #[ignore]
    fn explore_sinf_candidates() {
        let library = metal::msl::sinf_library();
        for (name, body) in [
            ("df raw", "return sinf_df(x).value;"),
            ("df flagged", "cr_result r = sinf_df(x); return r.hard ? NAN : r.value;"),
            ("t256 raw", "return sinf_t256(x).value;"),
            ("t256 flagged", "cr_result r = sinf_t256(x); return r.hard ? NAN : r.value;"),
            ("t256 then df", "cr_result r = sinf_t256(x); if (r.hard) r = sinf_df(x); return r.hard ? NAN : r.value;"),
            ("t256b raw", "return sinf_t256b(x).value;"),
            ("t256b flagged", "cr_result r = sinf_t256b(x); return r.hard ? NAN : r.value;"),
            ("t256c raw", "return sinf_t256c(x).value;"),
            ("t256c flagged", "cr_result r = sinf_t256c(x); return r.hard ? NAN : r.value;"),
            ("t256c then df", "cr_result r = sinf_t256c(x); if (r.hard) r = sinf_df(x); return r.hard ? NAN : r.value;"),
            ("t256b then df", "cr_result r = sinf_t256b(x); if (r.hard) r = sinf_df(x); return r.hard ? NAN : r.value;"),
        ] {
            println!("{name}:");
            gpu_report(&format!("{library}\nfloat candidate(float x) {{ {body} }}"), core_math_sinf_row);
        }
    }

    const SINF_CHAIN: &str = "cr_result r = sinf_t256c(x); if (r.hard) r = sinf_df(x); return r.hard ? sinf_hard(x) : r.value;";

    #[test]
    #[ignore]
    fn explore_sin_lean() {
        let library = metal::msl::sinf_library();
        for err in ["0x1p-37f", "0x1p-38f", "0x1p-39f"] {
            for (hot, hot_bits) in [(8, "0x82000000u"), (16, "0x83000000u")] {
                for variant in ["lean512", "lean1024", "cw512", "cw1024"] {
                    let body = format!(
                        "uint ax = as_type<uint>(x) << 1; \
                         if (ax >= 0x73000000u && ax < {hot_bits}) {{ cr_result r = sinf_{variant}(x); return r.hard ? NAN : r.value; }} \
                         {SINF_CHAIN}"
                    );
                    println!("{variant}, |x| < {hot}, err {err}:");
                    gpu_report(&format!("#define LEAN_ERR {err}\n{library}\nfloat candidate(float x) {{ {body} }}"), core_math_sinf_row);
                }
            }
        }
    }

    fn assert_correctly_rounded(body: &str) {
        let report = gpu_report(&format!("{}\nfloat candidate(float x) {{ {body} }}", metal::msl::sinf_library()), core_math_sinf_row);
        assert_eq!((report.count, report.flagged), (0, 0));
    }

    #[test]
    #[ignore]
    fn metal_sinf_with_hard_table_is_correctly_rounded() {
        assert_correctly_rounded("cr_result r = sinf_t256c(x); if (r.hard) r = sinf_df(x); return r.hard ? sinf_hard(x) : r.value;");
    }

    #[test]
    #[ignore]
    fn metal_sinf_with_cw512_is_correctly_rounded() {
        assert_correctly_rounded(&format!(
            "uint ax = as_type<uint>(x) << 1; \
             if (ax >= 0x73000000u && ax < 0x82000000u) {{ cr_result r = sinf_cw512(x); if (!r.hard) return r.value; }} \
             {SINF_CHAIN}"
        ));
    }

    #[test]
    #[ignore]
    fn metal_sinf_with_fixed_point_is_correctly_rounded() {
        assert_correctly_rounded("cr_result r = sinf_t256c(x); if (r.hard) r = sinf_df(x); if (r.hard) r = sinf_fixed(x); return r.hard ? NAN : r.value;");
    }

    #[test]
    #[ignore]
    fn metal_sinf_fixed_point_alone_is_correctly_rounded() {
        assert_correctly_rounded(
            "uint ax = as_type<uint>(x) << 1; \
             if (ax < 0x73000000u || ax >= 0xff000000u) return sinf_df(x).value; \
             cr_result r = sinf_fixed(x); return r.hard ? NAN : r.value;",
        );
    }

    #[test]
    #[ignore]
    fn generate_sinf_hard_table() {
        let library = metal::msl::sinf_library();
        let body = "cr_result r = sinf_t256c(x); if (r.hard) r = sinf_df(x); return r.hard ? NAN : r.value;";
        let report = gpu_report(&format!("{library}\nfloat candidate(float x) {{ {body} }}"), core_math_sinf_row);
        assert_eq!(report.count, 0);
        let mut keys: Vec<u32> = report.flagged_inputs.iter().map(|&x| x & 0x7fff_ffff).collect();
        keys.sort_unstable();
        keys.dedup();
        let mut rows = Vec::new();
        for &key in &keys {
            let (pos, neg) = (f32::from_bits(key), f32::from_bits(key | 0x8000_0000));
            assert_eq!(math::sinf(neg).to_bits(), math::sinf(pos).to_bits() ^ 0x8000_0000);
            rows.push(format!("uint2(0x{key:08x}u, 0x{:08x}u)", math::sinf(pos).to_bits()));
        }
        let table = rows.chunks(4).map(|row| row.join(", ")).collect::<Vec<_>>().join(",\n    ");
        let source = format!(
            "constant uint SINF_HARD_COUNT = {n}u;\nconstant uint2 SINF_HARD[{n}] = {{\n    {table}\n}};\n\n\
inline float sinf_hard(float x) {{\n    uint ax = as_type<uint>(x) & 0x7fffffffu;\n    uint lo = 0, hi = SINF_HARD_COUNT;\n    \
while (lo < hi) {{\n        uint mid = (lo + hi) / 2;\n        if (SINF_HARD[mid].x < ax) lo = mid + 1; else hi = mid;\n    }}\n    \
if (lo == SINF_HARD_COUNT || SINF_HARD[lo].x != ax) return NAN;\n    \
return as_type<float>(SINF_HARD[lo].y ^ (as_type<uint>(x) & 0x80000000u));\n}}\n",
            n = keys.len()
        );
        std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/../metal/msl/sinf_hard.metal"), source).unwrap();
        println!("{} flagged inputs, {} table entries", report.flagged, keys.len());
    }

    #[test]
    #[ignore]
    fn metal_precise_exp_is_not_correctly_rounded() {
        assert!(gpu_report("float candidate(float x) { return precise::exp(x); }", core_math_expf_row).count > 0);
    }
}
