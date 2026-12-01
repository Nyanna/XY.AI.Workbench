use crate::d::bench_error::BenchError;
use crate::d::gpu_kernel_error::GpuKernelError;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum MeasureError {
    /// No GPU support.
    Capability(String),
    Config(String),
    NoSamples,
    Bench(BenchError),
    Gpu(GpuKernelError),
    /// Error text of the `GpuRig`.
    Rig(String),
    /// CPU scan or pool failure.
    Compute(String),
}
