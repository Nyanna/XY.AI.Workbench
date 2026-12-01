use crate::d::library_kernel_source::LibraryKernelSource;
use candle_core::Device;

/// GPU implementation running the adapter kernels on CUDA device 0.
    pub(crate) struct GpuBatchCompute {
        pub(crate) device: Device,
        pub(crate) source: LibraryKernelSource,
    }

#[cfg(test)]
#[path = "test/gpu_batch_compute.rs"]
mod tests;
