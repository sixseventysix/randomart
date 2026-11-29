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

    fn assert_correctly_rounded(body: &str, reference: fn(&mut [f32])) {
        let report = gpu_report(&format!("{}\nfloat candidate(float x) {{ {body} }}", metal::msl::library()), reference);
        assert_eq!((report.count, report.flagged), (0, 0));
    }

    #[test]
    #[ignore]
    fn metal_sinf_cr_is_correctly_rounded() {
        assert_correctly_rounded("return sinf_cr(x);", core_math_sinf_row);
    }

    #[test]
    #[ignore]
    fn metal_cosf_cr_is_correctly_rounded() {
        assert_correctly_rounded("return cosf_cr(x);", core_math_cosf_row);
    }

    #[test]
    #[ignore]
    fn metal_expf_cr_is_correctly_rounded() {
        assert_correctly_rounded("return expf_cr(x);", core_math_expf_row);
    }

    #[test]
    #[ignore]
    fn metal_sinf_fixed_point_alone_is_correctly_rounded() {
        assert_correctly_rounded(
            "uint ax = as_type<uint>(x) << 1; \
             if (ax < 0x73000000u || ax >= 0xff000000u) return sinf_df(x).value; \
             cr_result r = sinf_fixed(x); return r.hard ? NAN : r.value;",
            core_math_sinf_row,
        );
    }

    #[test]
    #[ignore]
    fn metal_cosf_fixed_point_alone_is_correctly_rounded() {
        assert_correctly_rounded(
            "uint ax = as_type<uint>(x) << 1; \
             if (ax < 0x73000000u || ax >= 0xff000000u) return cosf_df(x).value; \
             cr_result r = cosf_fixed(x); return r.hard ? NAN : r.value;",
            core_math_cosf_row,
        );
    }

    #[derive(Clone, Copy, PartialEq)]
    enum Symmetry {
        Odd,
        Even,
        None,
    }

    fn generate_hard_table(name: &str, undecided: &str, reference: fn(&mut [f32]), exact: fn(f32) -> f32, symmetry: Symmetry) {
        let report = gpu_report(&format!("{}\nfloat candidate(float x) {{ {undecided} }}", metal::msl::library()), reference);
        assert_eq!(report.count, 0);
        let mask = if symmetry == Symmetry::None { !0 } else { 0x7fff_ffff };
        let mut keys: Vec<u32> = report.flagged_inputs.iter().map(|&x| x & mask).collect();
        keys.sort_unstable();
        keys.dedup();
        let rows: Vec<String> = keys
            .iter()
            .map(|&key| {
                let value = exact(f32::from_bits(key)).to_bits();
                let mirrored = exact(f32::from_bits(key | 0x8000_0000)).to_bits();
                match symmetry {
                    Symmetry::Odd => assert_eq!(mirrored, value ^ 0x8000_0000),
                    Symmetry::Even => assert_eq!(mirrored, value),
                    Symmetry::None => {}
                }
                format!("uint2(0x{key:08x}u, 0x{value:08x}u)")
            })
            .collect();
        let (key, sign) = match symmetry {
            Symmetry::Odd => ("as_type<uint>(x) & 0x7fffffffu", " ^ (as_type<uint>(x) & 0x80000000u)"),
            Symmetry::Even => ("as_type<uint>(x) & 0x7fffffffu", ""),
            Symmetry::None => ("as_type<uint>(x)", ""),
        };
        let upper = name.to_uppercase();
        let table = rows.chunks(4).map(|row| row.join(", ")).collect::<Vec<_>>().join(",\n    ");
        let source = format!(
            "constant uint {upper}_HARD_COUNT = {n}u;\nconstant uint2 {upper}_HARD[{n}] = {{\n    {table}\n}};\n\n\
inline float {name}_hard(float x) {{\n    uint key = {key};\n    uint lo = 0, hi = {upper}_HARD_COUNT;\n    \
while (lo < hi) {{\n        uint mid = (lo + hi) / 2;\n        if ({upper}_HARD[mid].x < key) lo = mid + 1; else hi = mid;\n    }}\n    \
if (lo == {upper}_HARD_COUNT || {upper}_HARD[lo].x != key) return NAN;\n    \
return as_type<float>({upper}_HARD[lo].y{sign});\n}}\n",
            n = keys.len()
        );
        std::fs::write(format!("{}/../metal/msl/{name}_hard.metal", env!("CARGO_MANIFEST_DIR")), source).unwrap();
        println!("{name}: {} flagged inputs, {} table entries", report.flagged, keys.len());
    }

    #[test]
    #[ignore]
    fn generate_sinf_hard_table() {
        let undecided = "cr_result r = sinf_t256c(x); if (r.hard) r = sinf_df(x); return r.hard ? NAN : r.value;";
        generate_hard_table("sinf", undecided, core_math_sinf_row, math::sinf, Symmetry::Odd);
    }

    #[test]
    #[ignore]
    fn generate_expf_hard_table() {
        let undecided = "cr_result r = expf_df(x); return r.hard ? NAN : r.value;";
        generate_hard_table("expf", undecided, core_math_expf_row, math::expf, Symmetry::None);
    }

    #[test]
    #[ignore]
    fn generate_cosf_hard_table() {
        let undecided = "cr_result r = cosf_t256c(x); if (r.hard) r = cosf_df(x); return r.hard ? NAN : r.value;";
        generate_hard_table("cosf", undecided, core_math_cosf_row, math::cosf, Symmetry::Even);
    }

    #[test]
    #[ignore]
    fn metal_precise_exp_is_not_correctly_rounded() {
        assert!(gpu_report("float candidate(float x) { return precise::exp(x); }", core_math_expf_row).count > 0);
    }
}
