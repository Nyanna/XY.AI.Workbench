#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::fake_event_embedding::FakeEventEmbedding;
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
