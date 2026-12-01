#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::fake_sink::FakeSink;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::journal::Journal;
use crate::b::region_handle::RegionHandle;
use crate::c::table_sink::TableSink;
use crate::a::lock::lock;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::atomic::Ordering;

impl TableSink for FakeSink {
    fn write_visible(&self, region: &RegionHandle, bytes: &[u8]) -> Result<(), String> {
        if self.panic_next.swap(false, Ordering::SeqCst) {
            panic!("sink panic");
        }
        if self.fail.load(Ordering::SeqCst) {
            return Err("boom".to_string());
        }
        self.journal.push("write".to_string());
        lock(&self.written).insert(region.offset(), bytes.to_vec());
        lock(&self.regions).push(*region);
        Ok(())
    }
}
