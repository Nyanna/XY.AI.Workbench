use crate::a::launch_outcome::LaunchOutcome;
use crate::b::region_handle::RegionHandle;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_segment_arena_new::tests::script_embedding::ScriptEmbedding;
use std::convert::Into;
use std::result::Result;
use std::string::String;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;

pub(crate) fn scriptedEmbedding(outcomes: Vec<Result<LaunchOutcome, String>>) -> Arc<ScriptEmbedding> {
    Arc::new(ScriptEmbedding {
        outcomes: Mutex::new(outcomes.into()),
        inputs: Mutex::new(Vec::new()),
    })
}
