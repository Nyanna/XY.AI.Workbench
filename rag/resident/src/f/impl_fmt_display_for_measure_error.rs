use crate::e::measure_error::MeasureError::Bench;
use crate::e::measure_error::MeasureError::Capability;
use crate::e::measure_error::MeasureError::Compute;
use crate::e::measure_error::MeasureError::Config;
use crate::e::measure_error::MeasureError::Gpu;
use crate::e::measure_error::MeasureError::NoSamples;
use crate::e::measure_error::MeasureError::Rig;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::d::bench_error::BenchError;
use crate::d::gpu_kernel_error::GpuKernelError;
use crate::e::measure_error::MeasureError;
use std::fmt;

impl Display for MeasureError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Capability(text) => write!(f, "capability missing: {text}"),
            Config(text) => write!(f, "invalid configuration: {text}"),
            NoSamples => write!(f, "no usable samples"),
            Bench(e) => write!(f, "benchmark workload: {e}"),
            Gpu(e) => write!(f, "gpu kernel: {e}"),
            Rig(text) => write!(f, "gpu rig: {text}"),
            Compute(text) => write!(f, "cpu compute: {text}"),
        }
    }
}
