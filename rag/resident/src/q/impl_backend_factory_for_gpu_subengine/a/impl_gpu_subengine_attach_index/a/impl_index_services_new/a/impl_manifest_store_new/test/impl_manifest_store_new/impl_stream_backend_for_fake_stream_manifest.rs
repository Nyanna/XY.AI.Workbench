#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::fake_event_manifest::FakeEventManifest;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::fake_stream_manifest::FakeStreamManifest;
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
