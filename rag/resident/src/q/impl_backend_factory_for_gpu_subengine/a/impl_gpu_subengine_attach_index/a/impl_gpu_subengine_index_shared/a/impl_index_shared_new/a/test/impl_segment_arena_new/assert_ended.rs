use crate::b::batch_error_kernel::BatchErrorKernel;
use crate::a::batch_id::BatchId;
use crate::g::batch_interface::BatchInterface;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_segment_arena_new::tests::script_embedding::ScriptEmbedding;
use crate::c::used_range::UsedRange;
use std::result::Result::Err;
use std::sync::Arc;

pub(crate) fn assert_ended(batch: &BatchInterface<Arc<ScriptEmbedding>>, id: BatchId) {
    assert_eq!(batch.end(id), Err(BatchErrorKernel::UnknownBatch(id)));
}
