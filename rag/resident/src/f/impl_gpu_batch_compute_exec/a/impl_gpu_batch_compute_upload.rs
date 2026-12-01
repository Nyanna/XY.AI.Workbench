use crate::a::compute_error::ComputeError;
use crate::a::float_batch::FloatBatch;
use crate::e::gpu_batch_compute::GpuBatchCompute;
use crate::a::lib_tensor::LibTensor;
use crate::b::backend_batch::backendBatch;
use candle_core::Tensor;
use std::clone::Clone;
use std::result::Result;

impl GpuBatchCompute {
    pub(crate) fn upload(&self, batch: &FloatBatch) -> Result<LibTensor, ComputeError> {
            Tensor::from_vec(batch.data.clone(), (batch.rows, batch.cols), &self.device)
                .map(LibTensor::from_lib)
                .map_err(backendBatch)
        }
}
