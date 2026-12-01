#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::fake_event_embedding::FakeEventEmbedding;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::fake_stream_embedding::FakeStreamEmbedding;
use crate::a::gpu_event_backend::GpuEventBackend;
use crate::b::stream_backend::StreamBackend;
use std::boxed::Box;
use std::clone::Clone;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;

impl StreamBackend for FakeStreamEmbedding {
    fn record_event(&self) -> Result<Box<dyn GpuEventBackend>, String> {
        self.log.lock().unwrap().push("record");
        if self.fail_record {
            return Err("record failed".to_string());
        }
        Ok(
            Box::new(FakeEventEmbedding {
                ready: self.ready.clone(),
                syncs: self.syncs.clone(),
            }),
        )
    }
}
