use cpu::vm::{Instruction, Program};
use std::fmt::Write;

const EPS: f32 = 1e-6;

pub(crate) struct Kernel {
    pub source: String,
    pub xs: Vec<f32>,
    pub ys: Vec<f32>,
}

fn float(v: f32) -> String {
    format!("as_type<float>(0x{:08x}u)", v.to_bits())
}

fn lower_channel(out: &mut String, channel: usize, program: &Program, x_base: usize, y_base: usize) -> String {
    let mut stack: Vec<String> = Vec::new();
    for (next, &instruction) in program.instructions().iter().enumerate() {
        let expr = match instruction {
            Instruction::XOnlySubtree(k) => format!("xs[{} * W + gid.x]", x_base + k),
            Instruction::YOnlySubtree(k) => format!("ys[{} * H + gid.y]", y_base + k),
            Instruction::Const(v) => float(v),
            Instruction::Sqrt | Instruction::Sin | Instruction::Cos | Instruction::Exp => {
                let a = stack.pop().unwrap();
                match instruction {
                    Instruction::Sqrt => format!("fmax(precise::sqrt({a}), 0.0f)"),
                    Instruction::Sin => format!("precise::sin({a})"),
                    Instruction::Cos => format!("precise::cos({a})"),
                    _ => format!("precise::exp({a})"),
                }
            }
            Instruction::Add | Instruction::Mult | Instruction::Div => {
                let a = stack.pop().unwrap();
                let b = stack.pop().unwrap();
                match instruction {
                    Instruction::Add => format!("({a} + {b}) / 2.0f"),
                    Instruction::Mult => format!("{a} * {b}"),
                    _ => format!("fabs({b}) > EPS ? {a} / {b} : 0.0f"),
                }
            }
            Instruction::Mix => {
                let a = stack.pop().unwrap();
                let b = stack.pop().unwrap();
                let c = stack.pop().unwrap();
                let d = stack.pop().unwrap();
                format!("({a} * {c} + {b} * {d}) / ({a} + {b} + EPS)")
            }
        };
        let name = format!("c{channel}_{next}");
        writeln!(out, "    float {name} = {expr};").unwrap();
        stack.push(name);
    }
    stack.pop().unwrap()
}

pub(crate) fn lower(programs: &[Program; 3], width: u32, height: u32) -> Kernel {
    let mut body = String::new();
    let mut results = Vec::new();
    let mut xs = Vec::new();
    let mut ys = Vec::new();
    for (channel, program) in programs.iter().enumerate() {
        let x_base = xs.len() / width as usize;
        let y_base = ys.len() / height as usize;
        xs.extend(program.cache().x_rows.iter().flatten());
        ys.extend(program.cache().y_values.iter().flatten());
        results.push(lower_channel(&mut body, channel, program, x_base, y_base));
    }

    let source = format!(
        r#"#include <metal_stdlib>
using namespace metal;
#pragma clang fp contract(off)

constant uint W = {width}u;
constant uint H = {height}u;
constant float EPS = {eps};

kernel void art_gen(constant float* xs [[buffer(0)]],
                    constant float* ys [[buffer(1)]],
                    device float* out [[buffer(2)]],
                    uint2 gid [[thread_position_in_grid]]) {{
    if (gid.x >= W || gid.y >= H) return;
{body}    uint i = (gid.y * W + gid.x) * 3;
    out[i] = {r};
    out[i + 1] = {g};
    out[i + 2] = {b};
}}
"#,
        eps = float(EPS),
        r = results[0],
        g = results[1],
        b = results[2],
    );
    Kernel { source, xs, ys }
}
