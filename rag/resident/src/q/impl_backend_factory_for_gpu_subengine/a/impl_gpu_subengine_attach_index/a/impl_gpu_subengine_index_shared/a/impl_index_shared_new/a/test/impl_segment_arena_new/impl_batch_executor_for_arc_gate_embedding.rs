use crate::f::batch_executor::BatchExecutor;
use crate::a::batch_id::BatchId;
use crate::c::batch_inputs::BatchInputs;
use crate::e::batch_spec::BatchSpec;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_segment_arena_new::tests::gate_embedding::GateEmbedding;
use crate::a::launch_outcome::LaunchOutcome;
use crate::c::range_cursor::RangeCursor;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::sync::Arc;

impl BatchExecutor for Arc<GateEmbedding> {
    fn launch(
        &self,
        _id: BatchId,
        _spec: &BatchSpec,
        _inputs: &BatchInputs,
        _queries_done: u32,
        _ranges: &mut [RangeCursor],
    ) -> Result<LaunchOutcome, String> {
        self.entered.lock().unwrap().send(()).unwrap();
        self.resume.lock().unwrap().recv().unwrap();
        Ok(LaunchOutcome::Hits { hits: 3 })
    }
}
