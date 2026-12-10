#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::fake_event_embedding::FakeEventEmbedding;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::fake_stream_embedding::FakeStreamEmbedding;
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
