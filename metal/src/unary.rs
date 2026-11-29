use crate::gpu::Compute;
use anyhow::Result;

#[derive(Clone, Copy, Debug)]
pub enum Inputs {
    AllBits,
    Range(f32, f32),
}

pub struct Unary {
    eval: Compute,
    throughput: Compute,
}

const KERNELS: &str = r#"
kernel void eval(device const float* in [[buffer(0)]],
                 device float* out [[buffer(1)]],
                 uint i [[thread_position_in_grid]]) {
    out[i] = candidate(in[i]);
}

kernel void throughput(device const uint* params [[buffer(0)]],
                       device uint* out [[buffer(1)]],
                       uint i [[thread_position_in_grid]]) {
    uint per_thread = params[0];
    float lo = as_type<float>(params[1]);
    float span = as_type<float>(params[2]);
    bool all_bits = params[3] != 0;
    uint acc = 0;
    for (uint k = 0; k < per_thread; k++) {
        uint bits = (i * per_thread + k) * 0x9e3779b1u;
        float x = all_bits ? as_type<float>(bits) : fma(float(bits >> 8), span, lo);
        acc ^= as_type<uint>(candidate(x));
    }
    out[i] = acc;
}
"#;

impl Unary {
    pub fn new(candidate: &str) -> Result<Self> {
        let source = format!("#include <metal_stdlib>\nusing namespace metal;\n#pragma clang fp contract(off)\n{candidate}\n{KERNELS}");
        Ok(Self { eval: Compute::new(&source, "eval")?, throughput: Compute::new(&source, "throughput")? })
    }

    pub fn eval(&self, values: &mut [f32]) -> Result<f64> {
        let (out, elapsed) = self.eval.run::<f32, f32>(&[values], values.len(), (values.len(), 1))?;
        values.copy_from_slice(&out);
        Ok(elapsed.as_secs_f64() * 1e9 / values.len() as f64)
    }

    pub fn throughput(&self, inputs: Inputs, threads: usize, per_thread: u32) -> Result<f64> {
        let (lo, span, all_bits) = match inputs {
            Inputs::AllBits => (0.0, 0.0, 1),
            Inputs::Range(lo, hi) => (lo, (hi - lo) / (1u32 << 24) as f32, 0),
        };
        let params = [per_thread, lo.to_bits(), span.to_bits(), all_bits];
        let (_, elapsed) = self.throughput.run::<u32, u32>(&[&params], threads, (threads, 1))?;
        Ok(elapsed.as_secs_f64() * 1e9 / (threads as f64 * per_thread as f64))
    }
}
