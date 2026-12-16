use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fake_event_manifest::FakeEventManifest;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fake_stream_manifest::FakeStreamManifest;
use crate::a::gpu_event_backend::GpuEventBackend;
use crate::b::stream_backend::StreamBackend;
use std::boxed::Box;
use std::clone::Clone;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::sync::Arc;

impl StreamBackend for FakeStreamManifest {
    fn record_event(&self) -> Result<Box<dyn GpuEventBackend>, String> {
        Ok(
            Box::new(FakeEventManifest {
                ready: Arc::clone(&self.ready),
            }),
        )
    }
}
