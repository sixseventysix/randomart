use anyhow::{Context, Result, anyhow};
use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::ProtocolObject;
use objc2_foundation::{NSArray, NSString, NSURL};
use objc2_metal::{
    MTLBuffer, MTLCommandBuffer, MTLCommandEncoder, MTLCommandQueue, MTLCompileOptions,
    MTLComputeCommandEncoder, MTLComputePipelineState, MTLCreateSystemDefaultDevice, MTLDevice, MTLDynamicLibrary,
    MTLLibrary, MTLLibraryOptimizationLevel, MTLLibraryType, MTLMathMode, MTLResourceOptions, MTLSize,
};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::ptr::NonNull;
use std::sync::OnceLock;
use std::time::Duration;

fn device() -> Result<Retained<ProtocolObject<dyn MTLDevice>>> {
    static DEVICE: OnceLock<Option<Retained<ProtocolObject<dyn MTLDevice>>>> = OnceLock::new();
    DEVICE.get_or_init(|| MTLCreateSystemDefaultDevice()).clone().context("no Metal device available")
}

fn compile(source: &str, options: &MTLCompileOptions) -> Result<Retained<ProtocolObject<dyn MTLLibrary>>> {
    options.setMathMode(MTLMathMode::Safe);
    device()?
        .newLibraryWithSource_options_error(&NSString::from_str(source), Some(options))
        .map_err(|e| anyhow!("Metal compile failed: {}", e.localizedDescription()))
}

pub struct DynamicLibrary(Retained<ProtocolObject<dyn MTLDynamicLibrary>>);

impl DynamicLibrary {
    pub fn new(source: &str, name: &str) -> Result<Self> {
        autoreleasepool(|_| {
            let options = MTLCompileOptions::new();
            options.setLibraryType(MTLLibraryType::Dynamic);
            options.setInstallName(Some(&NSString::from_str(name)));
            let library = compile(source, &options)?;
            let dynamic = device()?
                .newDynamicLibrary_error(&library)
                .map_err(|e| anyhow!("failed to create dynamic library: {}", e.localizedDescription()))?;
            Ok(Self(dynamic))
        })
    }

    pub fn save(&self, path: &str) -> Result<()> {
        let url = NSURL::fileURLWithPath(&NSString::from_str(path));
        self.0.serializeToURL_error(&url).map_err(|e| anyhow!("failed to save dynamic library: {}", e.localizedDescription()))
    }

    pub fn load(path: &str) -> Result<Self> {
        let url = NSURL::fileURLWithPath(&NSString::from_str(path));
        let dynamic = device()?
            .newDynamicLibraryWithURL_error(&url)
            .map_err(|e| anyhow!("failed to load dynamic library: {}", e.localizedDescription()))?;
        Ok(Self(dynamic))
    }

    pub fn cached(source: &str) -> Result<Self> {
        let mut hasher = DefaultHasher::new();
        source.hash(&mut hasher);
        let path = std::env::temp_dir().join(format!("randomart-{:016x}.metallib", hasher.finish()));
        let path = path.to_str().context("cache path is not UTF-8")?;
        if let Ok(library) = Self::load(path) {
            return Ok(library);
        }
        let library = Self::new(source, path)?;
        let partial = format!("{path}.{}", std::process::id());
        library.save(&partial)?;
        std::fs::rename(&partial, path)?;
        Ok(library)
    }
}

pub fn supports_dynamic_libraries() -> Result<bool> {
    Ok(device()?.supportsDynamicLibraries())
}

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
        Self::linked(source, entry, &[])
    }

    pub fn linked(source: &str, entry: &str, libraries: &[&DynamicLibrary]) -> Result<Self> {
        Self::build(source, entry, libraries, false)
    }

    pub fn build(source: &str, entry: &str, libraries: &[&DynamicLibrary], optimize_for_size: bool) -> Result<Self> {
        autoreleasepool(|_| {
            let device = device()?;
            let queue = device.newCommandQueue().context("failed to create Metal command queue")?;
            let linked: Vec<&ProtocolObject<dyn MTLDynamicLibrary>> = libraries.iter().map(|library| &*library.0).collect();
            let linked = NSArray::from_slice(&linked);
            let options = MTLCompileOptions::new();
            if optimize_for_size {
                options.setOptimizationLevel(MTLLibraryOptimizationLevel::Size);
            }
            if !libraries.is_empty() {
                options.setLibraries(Some(&linked));
            }
            let library = compile(source, &options)?;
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
