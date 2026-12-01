use crate::a::d_type::DType;
#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::lcg_gpu::LcgGpu;
#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::quantize::quantize;
use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn random_doc(rng: &mut LcgGpu, dtype: DType, n: usize) -> Vec<f32> {
        (0..n).map(|_| quantize(dtype, rng.next())).collect()
    }
