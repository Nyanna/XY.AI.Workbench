use crate::f::batch_executor::BatchExecutor;
use crate::a::batch_id::BatchId;
use crate::c::batch_inputs::BatchInputs;
use crate::e::batch_spec::BatchSpec;
use crate::a::launch_outcome::LaunchOutcome;
use crate::c::range_cursor::RangeCursor;
use crate::a::range_full::RangeFull;
use crate::b::region_handle::RegionHandle;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_segment_arena_new::tests::script_embedding::ScriptEmbedding;
use std::ops::Index;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::sync::Arc;

impl BatchExecutor for Arc<ScriptEmbedding> {
    fn launch(
        &self,
        _id: BatchId,
        _spec: &BatchSpec,
        inputs: &BatchInputs,
        _queries_done: u32,
        ranges: &mut [RangeCursor],
    ) -> Result<LaunchOutcome, String> {
        self.inputs.lock().unwrap().push(inputs.regions[0]);
        for r in ranges.iter_mut() {
            let _ = r.advance(64);
        }
        self.outcomes
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or(Ok(LaunchOutcome::Hits { hits: 0 }))
    }
}
