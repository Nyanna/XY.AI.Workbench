use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::f16_to_f32_embedding::f16_to_f32Embedding;
use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn f16_tableEmbedding() -> Vec<f64> {
    (0..=0x7BFFu16).map(|h| f16_to_f32Embedding(h) as f64).collect()
}
