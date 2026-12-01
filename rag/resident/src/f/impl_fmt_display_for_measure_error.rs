use crate::d::bench_error::BenchError;
use crate::d::gpu_kernel_error::GpuKernelError;
use crate::e::measure_error::MeasureError;
use std::fmt;

impl fmt::Display for MeasureError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MeasureError::Capability(text) => write!(f, "capability missing: {text}"),
            MeasureError::Config(text) => write!(f, "invalid configuration: {text}"),
            MeasureError::NoSamples => write!(f, "no usable samples"),
            MeasureError::Bench(e) => write!(f, "benchmark workload: {e}"),
            MeasureError::Gpu(e) => write!(f, "gpu kernel: {e}"),
            MeasureError::Rig(text) => write!(f, "gpu rig: {text}"),
            MeasureError::Compute(text) => write!(f, "cpu compute: {text}"),
        }
    }
}
