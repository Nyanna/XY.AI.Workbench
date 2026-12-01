#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::fake_event_embedding::FakeEventEmbedding;
use crate::a::gpu_event_backend::GpuEventBackend;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::sync::atomic::Ordering;

impl GpuEventBackend for FakeEventEmbedding {
    fn query(&self) -> Result<bool, String> {
        Ok(self.ready.load(Ordering::SeqCst))
    }

    fn synchronize(&self) -> Result<(), String> {
        self.syncs.fetch_add(1, Ordering::SeqCst);
        self.ready.store(true, Ordering::SeqCst);
        Ok(())
    }
}
