use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fake_event_embedding::FakeEventEmbedding;
use crate::a::gpu_event_backend::GpuEventBackend;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::sync::atomic::Ordering::SeqCst;

impl GpuEventBackend for FakeEventEmbedding {
    fn query(&self) -> Result<bool, String> {
        Ok(self.ready.load(SeqCst))
    }

    fn synchronize(&self) -> Result<(), String> {
        self.syncs.fetch_add(1, SeqCst);
        self.ready.store(true, SeqCst);
        Ok(())
    }
}
