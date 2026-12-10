use crate::d::bench_error::BenchError;
use crate::d::gpu_kernel_error::GpuKernelError;
use crate::e::measure_error::MeasureError;
use std::clone::Clone;
use std::string::String;
use std::string::ToString;

impl MeasureError {
    /// The cause without the variant prefix.
    pub(crate) fn cause_text(&self) -> String {
        match self {
            MeasureError::Capability(t)
            | MeasureError::Config(t)
            | MeasureError::Rig(t)
            | MeasureError::Compute(t) => t.clone(),
            MeasureError::NoSamples => self.to_string(),
            MeasureError::Bench(e) => e.to_string(),
            MeasureError::Gpu(e) => e.to_string(),
        }
    }
}

#[cfg(test)]
#[path = "test/impl_measure_error_cause_text.rs"]
mod tests;
