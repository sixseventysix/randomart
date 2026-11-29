use anyhow::{Context, Result, anyhow};
use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::ProtocolObject;
use objc2_foundation::NSString;
use objc2_metal::{
    MTLBuffer, MTLCommandBuffer, MTLCommandEncoder, MTLCommandQueue, MTLCompileOptions,
    MTLComputeCommandEncoder, MTLComputePipelineState, MTLCreateSystemDefaultDevice, MTLDevice,
    MTLLibrary, MTLMathMode, MTLResourceOptions, MTLSize,
};
use std::ptr::NonNull;
use std::time::Duration;

type Buffer = Retained<ProtocolObject<dyn MTLBuffer>>;

mod sealed {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for u32 {}
}

pub trait Scalar: sealed::Sealed + Copy + Default {}
impl Scalar for f32 {}
impl Scalar for u32 {}

pub struct Compute {
    device: Retained<ProtocolObject<dyn MTLDevice>>,
    queue: Retained<ProtocolObject<dyn MTLCommandQueue>>,
    pipeline: Retained<ProtocolObject<dyn MTLComputePipelineState>>,
}

impl Compute {
    pub fn new(source: &str, entry: &str) -> Result<Self> {
        autoreleasepool(|_| {
            let device = MTLCreateSystemDefaultDevice().context("no Metal device available")?;
            let queue = device.newCommandQueue().context("failed to create Metal command queue")?;
            let options = MTLCompileOptions::new();
            options.setMathMode(MTLMathMode::Safe);
            let library = device
                .newLibraryWithSource_options_error(&NSString::from_str(source), Some(&options))
                .map_err(|e| anyhow!("Metal compile failed: {}", e.localizedDescription()))?;
            let function = library
                .newFunctionWithName(&NSString::from_str(entry))
                .with_context(|| format!("kernel '{entry}' missing from the compiled library"))?;
            let pipeline = device
                .newComputePipelineStateWithFunction_error(&function)
                .map_err(|e| anyhow!("failed to create compute pipeline: {}", e.localizedDescription()))?;
            Ok(Self { device, queue, pipeline })
        })
    }

    fn upload<T: Scalar>(&self, data: &[T]) -> Result<Buffer> {
        let data = if data.is_empty() { &[T::default()][..] } else { data };
        let bytes = NonNull::from(data).cast();
        unsafe { self.device.newBufferWithBytes_length_options(bytes, size_of_val(data), MTLResourceOptions::StorageModeShared) }
            .context("failed to allocate input buffer")
    }

    pub fn run<T: Scalar, U: Scalar>(&self, inputs: &[&[T]], output_len: usize, grid: (usize, usize)) -> Result<(Vec<U>, Duration)> {
        autoreleasepool(|_| {
            let inputs = inputs.iter().map(|data| self.upload(data)).collect::<Result<Vec<_>>>()?;
            let out = self
                .device
                .newBufferWithLength_options(output_len.max(1) * size_of::<U>(), MTLResourceOptions::StorageModeShared)
                .context("failed to allocate output buffer")?;

            let commands = self.queue.commandBuffer().context("failed to create command buffer")?;
            let encoder = commands.computeCommandEncoder().context("failed to create compute encoder")?;
            encoder.setComputePipelineState(&self.pipeline);
            for (index, buffer) in inputs.iter().chain([&out]).enumerate() {
                unsafe { encoder.setBuffer_offset_atIndex(Some(buffer), 0, index) };
            }

            let simd = self.pipeline.threadExecutionWidth();
            let rows = (self.pipeline.maxTotalThreadsPerThreadgroup() / simd).min(grid.1.max(1));
            let group = MTLSize { width: simd, height: rows, depth: 1 };
            encoder.dispatchThreads_threadsPerThreadgroup(MTLSize { width: grid.0, height: grid.1, depth: 1 }, group);
            encoder.endEncoding();
            commands.commit();
            commands.waitUntilCompleted();
            if let Some(error) = commands.error() {
                return Err(anyhow!("Metal kernel failed: {}", error.localizedDescription()));
            }
            let elapsed = Duration::from_secs_f64((commands.GPUEndTime() - commands.GPUStartTime()).max(0.0));

            let values = unsafe { std::slice::from_raw_parts(out.contents().cast::<U>().as_ptr(), output_len) };
            Ok((values.to_vec(), elapsed))
        })
    }
}
