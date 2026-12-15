use crate::a::lib_tensor::LibTensor;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::tensor_of::tensor_of;
use candle_core::DType;

pub(crate) fn result(n: usize, dim: usize) -> LibTensor {
    tensor_of(DType::F32, &[n, dim])
}
