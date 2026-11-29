use crate::codegen::Kernel;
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

type Buffer = Retained<ProtocolObject<dyn MTLBuffer>>;

fn upload(device: &ProtocolObject<dyn MTLDevice>, data: &[f32]) -> Result<Buffer> {
    let data = if data.is_empty() { &[0.0][..] } else { data };
    let bytes = NonNull::from(data).cast();
    unsafe { device.newBufferWithBytes_length_options(bytes, size_of_val(data), MTLResourceOptions::StorageModeShared) }
        .context("failed to allocate input buffer")
}

pub(crate) fn run(kernel: &Kernel, width: u32, height: u32) -> Result<Vec<f32>> {
    autoreleasepool(|_| dispatch(kernel, width, height))
}

fn dispatch(kernel: &Kernel, width: u32, height: u32) -> Result<Vec<f32>> {
    let device = MTLCreateSystemDefaultDevice().context("no Metal device available")?;
    let queue = device.newCommandQueue().context("failed to create Metal command queue")?;

    let options = MTLCompileOptions::new();
    options.setMathMode(MTLMathMode::Safe);
    let library = device
        .newLibraryWithSource_options_error(&NSString::from_str(&kernel.source), Some(&options))
        .map_err(|e| anyhow!("Metal compile failed: {}", e.localizedDescription()))?;
    let function = library
        .newFunctionWithName(&NSString::from_str("art_gen"))
        .context("kernel 'art_gen' missing from the compiled library")?;
    let pipeline = device
        .newComputePipelineStateWithFunction_error(&function)
        .map_err(|e| anyhow!("failed to create compute pipeline: {}", e.localizedDescription()))?;

    let xs = upload(&device, &kernel.xs)?;
    let ys = upload(&device, &kernel.ys)?;
    let len = width as usize * height as usize * 3;
    let out = device
        .newBufferWithLength_options(len * size_of::<f32>(), MTLResourceOptions::StorageModeShared)
        .context("failed to allocate output buffer")?;

    let commands = queue.commandBuffer().context("failed to create command buffer")?;
    let encoder = commands.computeCommandEncoder().context("failed to create compute encoder")?;
    encoder.setComputePipelineState(&pipeline);
    unsafe {
        encoder.setBuffer_offset_atIndex(Some(&xs), 0, 0);
        encoder.setBuffer_offset_atIndex(Some(&ys), 0, 1);
        encoder.setBuffer_offset_atIndex(Some(&out), 0, 2);
    }

    let simd = pipeline.threadExecutionWidth();
    let group = MTLSize { width: simd, height: pipeline.maxTotalThreadsPerThreadgroup() / simd, depth: 1 };
    let grid = MTLSize { width: width as usize, height: height as usize, depth: 1 };
    encoder.dispatchThreads_threadsPerThreadgroup(grid, group);
    encoder.endEncoding();
    commands.commit();
    commands.waitUntilCompleted();
    if let Some(error) = commands.error() {
        return Err(anyhow!("Metal kernel failed: {}", error.localizedDescription()));
    }

    let values = unsafe { std::slice::from_raw_parts(out.contents().cast::<f32>().as_ptr(), len) };
    Ok(values.to_vec())
}
