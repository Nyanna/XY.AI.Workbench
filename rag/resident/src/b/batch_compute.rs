use crate::a::batch_kernel::BatchKernel;
use crate::a::compute_error::ComputeError;
use crate::a::device_kind::DeviceKind;
use crate::a::float_batch::FloatBatch;
use std::marker::Send;
use std::marker::Sync;
use std::result::Result;

/// Swappable float-batch to float-batch compute interface.
pub(crate) trait BatchCompute: Send + Sync {
    fn kind(&self) -> DeviceKind;
    fn run(
        &self,
        kernel: BatchKernel,
        inputs: &[&FloatBatch],
    ) -> Result<FloatBatch, ComputeError>;
}
