use crate::b::region_handle::RegionHandle;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::switch_sink::SwitchSink;
use crate::c::table_sink::TableSink;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::atomic::Ordering;

impl TableSink for SwitchSink {
    fn write_visible(
        &self,
        _region: &RegionHandle,
        _bytes: &[u8],
    ) -> Result<(), String> {
        if self.fail.load(Ordering::SeqCst) {
            return Err("table sink down".to_string());
        }
        Ok(())
    }
}
