use crate::a::lib_tensor::LibTensor;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::tensor_of::tensor_of;
use candle_core::DType;

pub(crate) fn result(n: usize, dim: usize) -> LibTensor {
    tensor_of(DType::F32, &[n, dim])
}
