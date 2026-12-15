use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fake_event_embedding::FakeEventEmbedding;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fake_stream_embedding::FakeStreamEmbedding;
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
