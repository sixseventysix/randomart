#![cfg(target_os = "macos")]

mod codegen;
mod gpu;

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
    let values = gpu::run(&kernel, width, height)?;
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
