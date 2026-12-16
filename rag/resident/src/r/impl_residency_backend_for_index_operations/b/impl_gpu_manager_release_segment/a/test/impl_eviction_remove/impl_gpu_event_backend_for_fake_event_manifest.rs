use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fake_event_manifest::FakeEventManifest;
use crate::a::gpu_event_backend::GpuEventBackend;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::sync::atomic::Ordering::SeqCst;

impl GpuEventBackend for FakeEventManifest {
    fn query(&self) -> Result<bool, String> {
        Ok(self.ready.load(SeqCst))
    }

    fn synchronize(&self) -> Result<(), String> {
        Ok(())
    }
}
