#![cfg(target_os = "macos")]

mod codegen;
pub mod gpu;
pub mod msl;
pub mod unary;

use anyhow::{Result, ensure};
use cpu::vm::compile;
use randomart::{
    op::Op,
    pcfg::OpGenerator,
    pixel::{PixelBuffer, positions, to_byte},
    seed::derive_seeds,
};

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
    let (values, _) = gpu::Compute::new(&kernel.source, "art_gen")?.run::<f32, f32>(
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

    const CHAIN: &str = "cr_result r = sinf_t256c(x); if (r.hard) r = sinf_df(x); return r.hard ? sinf_hard(x) : r.value;";
    const HOT: &str = "uint ax = as_type<uint>(x) << 1; if (ax >= 0x73000000u && ax < 0x82000000u) { cr_result r = sinf_cw512(x); if (!r.hard) return r.value; }";

    fn time(source: &str, xs: &[f32], ys: &[f32], size: u32) -> f64 {
        let compute = gpu::Compute::new(source, "art_gen").unwrap();
        let len = (size * size * 3) as usize;
        (0..5)
            .map(|_| compute.run::<f32, f32>(&[xs, ys], len, (size as usize, size as usize)).unwrap().1.as_secs_f64())
            .fold(f64::INFINITY, f64::min)
    }

    #[test]
    #[ignore]
    fn sin_variants_in_real_kernels() {
        let size = 2048;
        let variants = [
            ("precise::sin", String::new()),
            ("chain inline", format!("inline float sin_cr(float x) {{ {CHAIN} }}\n")),
            ("cw512 + inline chain", format!("inline float sin_cr(float x) {{ {HOT} {CHAIN} }}\n")),
            ("cw512 + noinline chain", format!("__attribute__((noinline)) float sin_slow(float x) {{ {CHAIN} }}\ninline float sin_cr(float x) {{ {HOT} return sin_slow(x); }}\n")),
            ("cw512 unchecked", "inline float sin_cr(float x) { return sinf_cw512(x).value; }\n".to_string()),
        ];
        let mut texts: Vec<(String, u32)> = vec![("hello world".into(), 8), ("randomart".into(), 12), ("colour".into(), 16)];
        for i in 0..6 {
            texts.push((format!("kernel {i}"), 10 + 2 * (i % 3)));
        }
        let mut totals = vec![0.0; variants.len()];
        for (text, depth) in &texts {
            let channels = derive_seeds(text).map(|seed| OpGenerator::new(seed, *depth).collect::<Vec<Op>>());
            let (xs, ys) = (positions(size), positions(size));
            let programs = channels.each_ref().map(|ops| compile(ops, &xs, &ys));
            let kernel = codegen::lower(&programs, size, size);
            let sites = kernel.source.matches("precise::sin(").count();
            let mut line = format!("{text:>12} d{depth:<2} {sites:>4} sin sites:");
            for (v, (name, definition)) in variants.iter().enumerate() {
                let source = if definition.is_empty() {
                    kernel.source.clone()
                } else {
                    let library = format!("#define LEAN_ERR 0x1p-39f\n{}{definition}", msl::sinf_library());
                    kernel
                        .source
                        .replacen("#pragma clang fp contract(off)\n", &format!("#pragma clang fp contract(off)\n{library}"), 1)
                        .replace("precise::sin(", "sin_cr(")
                };
                let seconds = time(&source, &kernel.xs, &kernel.ys, size);
                totals[v] += seconds;
                line += &format!("  {name} {:.1} ms", seconds * 1e3);
            }
            println!("{line}");
        }
        for (v, (name, _)) in variants.iter().enumerate() {
            println!("TOTAL {name:24} {:8.1} ms  {:.2}x precise", totals[v] * 1e3, totals[v] / totals[0]);
        }
    }
}
