use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::counting_sink::CountingSink;
use crate::b::region_handle::RegionHandle;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::sink_error_const::SINK_ERROR;
use crate::c::table_sink::TableSink;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::atomic::Ordering::SeqCst;

impl TableSink for CountingSink {
    fn write_visible(
        &self,
        _region: &RegionHandle,
        _bytes: &[u8],
    ) -> Result<(), String> {
        if self.remaining.fetch_sub(1, SeqCst) <= 0 {
            return Err(SINK_ERROR.to_string());
        }
        Ok(())
    }
}
