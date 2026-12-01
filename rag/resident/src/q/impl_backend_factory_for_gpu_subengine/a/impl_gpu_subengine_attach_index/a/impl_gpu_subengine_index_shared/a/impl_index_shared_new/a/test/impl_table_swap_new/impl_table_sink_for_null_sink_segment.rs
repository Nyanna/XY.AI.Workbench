#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::null_sink_segment::NullSinkSegment;
use crate::b::region_handle::RegionHandle;
use crate::c::table_sink::TableSink;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;

impl TableSink for NullSinkSegment {
    fn write_visible(
        &self,
        _region: &RegionHandle,
        _bytes: &[u8],
    ) -> Result<(), String> {
        Ok(())
    }
}
