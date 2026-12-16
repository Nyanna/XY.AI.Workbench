use crate::r::gpu_handle_factory_with_scoring::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::f16_to_f32_embedding::f16_to_f32Embedding;
use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn f16_tableEmbedding() -> Vec<f64> {
    (0..=0x7BFFu16).map(|h| f16_to_f32Embedding(h) as f64).collect()
}
