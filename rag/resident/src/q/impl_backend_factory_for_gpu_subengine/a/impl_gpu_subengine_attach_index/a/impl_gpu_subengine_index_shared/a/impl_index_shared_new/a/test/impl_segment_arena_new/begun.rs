use crate::b::batch_error_kernel::BatchErrorKernel;
use crate::a::batch_id::BatchId;
use crate::g::batch_interface::BatchInterface;
use crate::b::batch_mode::BatchMode;
use crate::e::batch_spec::BatchSpec;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_segment_arena_new::tests::script_embedding::ScriptEmbedding;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_segment_arena_new::tests::spec_embedding::specEmbedding;
use std::clone::Clone;
use std::sync::Arc;

pub(crate) fn begun(script: &Arc<ScriptEmbedding>) -> (BatchInterface<Arc<ScriptEmbedding>>, BatchId) {
    let batch = BatchInterface::new(Arc::clone(script));
    let id = batch.begin(specEmbedding(), BatchMode::Normal).unwrap();
    (batch, id)
}
