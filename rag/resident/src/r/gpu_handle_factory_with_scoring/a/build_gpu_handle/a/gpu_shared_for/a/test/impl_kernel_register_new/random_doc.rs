use crate::a::d_type_d::DTypeD;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::lcg_gpu::LcgGpu;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::quantize::quantize;
use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn random_doc(rng: &mut LcgGpu, dtype: DTypeD, n: usize) -> Vec<f32> {
        (0..n).map(|_| quantize(dtype, rng.next())).collect()
    }
