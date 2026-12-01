#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_segment_arena_new::tests::fixed_embedding::FixedEmbedding;
use std::result::Result;
use std::string::String;
use std::sync::Mutex;
use std::vec::Vec;

pub(crate) fn fixedEmbedding(values: Vec<Result<u64, String>>) -> FixedEmbedding {
    FixedEmbedding(values, Mutex::new(0))
}
