use crate::a::d_type::DType;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::lcg_gpu::LcgGpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::quantize::quantize;
use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn random_doc(rng: &mut LcgGpu, dtype: DType, n: usize) -> Vec<f32> {
        (0..n).map(|_| quantize(dtype, rng.next())).collect()
    }
