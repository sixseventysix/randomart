#![cfg(target_os = "macos")]

mod codegen;
pub mod gpu;
pub mod msl;
pub mod unary;

use anyhow::{Result, ensure};
use cpu::vm::compile;
use std::sync::OnceLock;
use randomart::{
    op::Op,
    pcfg::OpGenerator,
    pixel::{PixelBuffer, positions, to_byte},
    seed::derive_seeds,
};

fn math_library() -> Result<&'static gpu::DynamicLibrary> {
    static MATH: OnceLock<gpu::DynamicLibrary> = OnceLock::new();
    if let Some(library) = MATH.get() {
        return Ok(library);
    }
    let library = gpu::DynamicLibrary::cached(&format!("{}{}", msl::HEADER, msl::library()))?;
    Ok(MATH.get_or_init(|| library))
}

pub fn render(channels: &[Vec<Op>; 3], width: u32, height: u32) -> Result<PixelBuffer> {
    let mut buf = PixelBuffer::new(width, height);
    if buf.data.is_empty() {
        return Ok(buf);
    }
    let xs = positions(width);
    let ys = positions(height);
    let programs = channels.each_ref().map(|ops| compile(ops, &xs, &ys));
    let kernel = codegen::lower(&programs, width, height);
    ensure!(
        [buf.data.len(), kernel.xs.len(), kernel.ys.len()].iter().all(|&len| len <= u32::MAX as usize),
        "{width}x{height} is too large for the Metal kernel's 32-bit indices"
    );
    let (values, _) = gpu::Compute::linked(&kernel.source, "art_gen", &[math_library()?])?.run::<f32, f32>(
        &[&kernel.xs, &kernel.ys],
        buf.data.len(),
        (width as usize, height as usize),
    )?;
    for (byte, value) in buf.data.iter_mut().zip(values) {
        *byte = to_byte(value);
    }
    Ok(buf)
}

pub fn randomart(text: &str, depth: u32, width: u32, height: u32) -> Result<PixelBuffer> {
    let seeds = derive_seeds(text);
    let expressions = seeds.map(|seed| OpGenerator::new(seed, depth).collect());
    render(&expressions, width, height)
}

#[cfg(test)]
mod kernel_experiment {
    use super::*;

    fn measure(source: &str, libraries: &[&gpu::DynamicLibrary], optimize_for_size: bool, xs: &[f32], ys: &[f32], size: u32, runs: usize) -> (f64, f64, Vec<f32>) {
        let start = std::time::Instant::now();
        let compute = gpu::Compute::build(source, "art_gen", libraries, optimize_for_size).unwrap();
        let compile = start.elapsed().as_secs_f64();
        let len = (size * size * 3) as usize;
        let mut values = Vec::new();
        let mut draw = f64::INFINITY;
        for _ in 0..runs {
            let (out, elapsed) = compute.run::<f32, f32>(&[xs, ys], len, (size as usize, size as usize)).unwrap();
            draw = draw.min(elapsed.as_secs_f64());
            values = out;
        }
        (compile, draw, values)
    }

    #[test]
    #[ignore]
    fn render_breakdown() {
        for (text, depth, size) in [("x1", 12, 2048u32), ("x1", 12, 4096), ("y2", 16, 2048)] {
            let t = std::time::Instant::now();
            let channels = derive_seeds(text).map(|seed| OpGenerator::new(seed, depth).collect::<Vec<Op>>());
            let (xs, ys) = (positions(size), positions(size));
            let programs = channels.each_ref().map(|ops| compile(ops, &xs, &ys));
            let precompute = t.elapsed();
            let t = std::time::Instant::now();
            let kernel = codegen::lower(&programs, size, size);
            let lower = t.elapsed();
            let t = std::time::Instant::now();
            let compute = gpu::Compute::linked(&kernel.source, "art_gen", &[math_library().unwrap()]).unwrap();
            let build = t.elapsed();
            let t = std::time::Instant::now();
            let len = (size * size * 3) as usize;
            let (values, draw) = compute.run::<f32, f32>(&[&kernel.xs, &kernel.ys], len, (size as usize, size as usize)).unwrap();
            let run = t.elapsed();
            let t = std::time::Instant::now();
            let bytes: Vec<u8> = values.iter().map(|&v| to_byte(v)).collect();
            let convert = t.elapsed();
            println!(
                "{text} d{depth} {size}²: precompute {precompute:.1?} lower {lower:.1?} build {build:.1?} run {run:.1?} (gpu {draw:.1?}) convert {convert:.1?} [{}]",
                bytes.len()
            );
        }
    }

    #[test]
    #[ignore]
    fn noinline_diagnosis() {
        let size = 256;
        let channels = derive_seeds("fresh diagnosis").map(|seed| OpGenerator::new(seed, 12).collect::<Vec<Op>>());
        let (xs, ys) = (positions(size), positions(size));
        let programs = channels.each_ref().map(|ops| compile(ops, &xs, &ys));
        let kernel = codegen::lower(&programs, size, size);
        let noinline = |source: &str| {
            source
                .replace("float sinf_cr(float x) {", "__attribute__((noinline)) float sinf_cr(float x) {")
                .replace("float cosf_cr(float x) {", "__attribute__((noinline)) float cosf_cr(float x) {")
                .replace("float expf_cr(float x) {", "__attribute__((noinline)) float expf_cr(float x) {")
        };
        let inline_all = kernel.source.replace(msl::IMPORTS, &msl::library());
        let hot = kernel.source.replace(msl::IMPORTS, &msl::hot());
        let path = std::env::temp_dir().join("randomart-diagnosis-cold.metallib");
        let path = path.to_str().unwrap();
        let cold = gpu::DynamicLibrary::new(&format!("{}{}", msl::HEADER, msl::cold()), path).unwrap();
        cold.save(path).unwrap();
        let reference = measure(&inline_all, &[], false, &kernel.xs, &kernel.ys, size, 1).2;
        for (name, source, libraries) in [
            ("noinline entries, no dylib", noinline(&inline_all), vec![]),
            ("inline entries, cold dylib", hot.clone(), vec![&cold]),
            ("noinline entries, cold dylib", noinline(&hot), vec![&cold]),
        ] {
            let values = measure(&source, &libraries, false, &kernel.xs, &kernel.ys, size, 1).2;
            let differing = values.iter().zip(&reference).filter(|(a, b)| a.to_bits() != b.to_bits() && !(a.is_nan() && b.is_nan())).count();
            println!("DIAG {name}: {differing} of {} values differ", values.len());
        }
    }

    #[test]
    #[ignore]
    fn compile_and_draw_in_real_kernels() {
        let size: u32 = std::env::var("SIZE").map(|s| s.parse().unwrap()).unwrap_or(2048);
        let tag = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let trees: usize = std::env::var("TREES").map(|s| s.parse().unwrap()).unwrap_or(9);
        let runs: usize = std::env::var("RUNS").map(|s| s.parse().unwrap()).unwrap_or(5);
        let texts: Vec<(String, u32)> = (0..trees).map(|i| (format!("fresh {tag} {i}"), 8 + 2 * (i as u32 % 5))).collect();
        let library = msl::library();
        let header = msl::HEADER;
        let build = |name: &str, source: String| {
            let path = std::env::temp_dir().join(format!("randomart-experiment-{name}-{tag}.metallib"));
            let path = path.to_str().unwrap();
            let start = std::time::Instant::now();
            let library = gpu::DynamicLibrary::new(&source, path).unwrap();
            library.save(path).unwrap();
            println!("one-time: {name} dynamic library {:.0} ms", start.elapsed().as_secs_f64() * 1e3);
            library
        };
        let cold = build("cold", format!("{header}{}", msl::cold()));
        let full = build("full", format!("{header}{library}"));
        let names = [
            "builtin, no library",
            "all inline",
            "hot inline + cold linked",
            "hot inline + cold linked, size",
            "all linked",
            "all linked, size",
        ];
        let mut totals = vec![(0.0, 0.0); names.len()];
        for (text, depth) in &texts {
            let channels = derive_seeds(text).map(|seed| OpGenerator::new(seed, *depth).collect::<Vec<Op>>());
            let (xs, ys) = (positions(size), positions(size));
            let programs = channels.each_ref().map(|ops| compile(ops, &xs, &ys));
            let kernel = codegen::lower(&programs, size, size);
            let builtin = kernel.source.replace(msl::IMPORTS, "").replace("sinf_cr(", "precise::sin(").replace("cosf_cr(", "precise::cos(").replace("expf_cr(", "precise::exp(");
            let inline = kernel.source.replace(msl::IMPORTS, &library);
            let hot = kernel.source.replace(msl::IMPORTS, &msl::hot());
            let variants: [(&str, Vec<&gpu::DynamicLibrary>, bool); 6] = [
                (&builtin, vec![], false),
                (&inline, vec![], false),
                (&hot, vec![&cold], false),
                (&hot, vec![&cold], true),
                (&kernel.source, vec![&full], false),
                (&kernel.source, vec![&full], true),
            ];
            let mut line = format!("{text:>12} d{depth:<2}");
            let mut reference = Vec::new();
            for (v, (source, libraries, size_level)) in variants.iter().enumerate() {
                let (compile, draw, values) = measure(source, libraries, *size_level, &kernel.xs, &kernel.ys, size, runs);
                if v == 1 {
                    reference = values;
                } else if v > 1 {
                    let differing: Vec<(usize, f32, f32)> = values
                        .iter()
                        .zip(&reference)
                        .enumerate()
                        .filter(|(_, (a, b))| a.to_bits() != b.to_bits() && !(a.is_nan() && b.is_nan()))
                        .map(|(i, (a, b))| (i, *a, *b))
                        .collect();
                    assert!(differing.is_empty(), "{} differs at {} of {} values, e.g. {:?}", names[v], differing.len(), values.len(), &differing[..differing.len().min(4)]);
                }
                totals[v].0 += compile;
                totals[v].1 += draw;
                line += &format!("  [{v}] {:.0}/{:.1}", compile * 1e3, draw * 1e3);
            }
            println!("{line}   (compile ms / draw ms)");
        }
        for (name, (compile, draw)) in names.iter().zip(&totals) {
            println!("TOTAL {name:34} compile {:7.0} ms  draw {:7.1} ms  total {:7.0} ms", compile * 1e3, draw * 1e3, (compile + draw) * 1e3);
        }
    }
}
