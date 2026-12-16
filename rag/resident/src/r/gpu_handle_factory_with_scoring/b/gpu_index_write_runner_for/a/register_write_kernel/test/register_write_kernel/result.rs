use candle_core::DType;
use crate::a::lib_tensor::LibTensor;
use crate::r::gpu_handle_factory_with_scoring::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::tensor_of::tensor_of;

pub(crate) fn result(n: usize, dim: usize) -> LibTensor {
    tensor_of(DType::F32, &[n, dim])
}
