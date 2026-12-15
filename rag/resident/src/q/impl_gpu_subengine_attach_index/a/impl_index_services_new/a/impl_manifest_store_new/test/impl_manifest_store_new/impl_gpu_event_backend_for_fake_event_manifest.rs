use crate::q::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::fake_event_manifest::FakeEventManifest;
use crate::a::gpu_event_backend::GpuEventBackend;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

impl GpuEventBackend for FakeEventManifest {
    fn query(&self) -> Result<bool, String> {
        Ok(self.ready.load(SeqCst))
    }

    fn synchronize(&self) -> Result<(), String> {
        Ok(())
    }
}
