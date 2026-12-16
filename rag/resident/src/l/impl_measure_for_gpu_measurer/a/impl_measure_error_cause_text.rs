use crate::d::bench_error::BenchError;
use crate::d::gpu_kernel_error::GpuKernelError;
use crate::e::measure_error::MeasureError;
use crate::e::measure_error::MeasureError::Bench;
use crate::e::measure_error::MeasureError::Capability;
use crate::e::measure_error::MeasureError::Compute;
use crate::e::measure_error::MeasureError::Config;
use crate::e::measure_error::MeasureError::Gpu;
use crate::e::measure_error::MeasureError::NoSamples;
use crate::e::measure_error::MeasureError::Rig;
use std::clone::Clone;
use std::string::String;
use std::string::ToString;

impl MeasureError {
    /// The cause without the variant prefix.
    pub(crate) fn cause_text(&self) -> String {
        match self {
            Capability(t)
            | Config(t)
            | Rig(t)
            | Compute(t) => t.clone(),
            NoSamples => self.to_string(),
            Bench(e) => e.to_string(),
            Gpu(e) => e.to_string(),
        }
    }
}

#[cfg(test)]
#[path = "test/impl_measure_error_cause_text.rs"]
mod tests;
