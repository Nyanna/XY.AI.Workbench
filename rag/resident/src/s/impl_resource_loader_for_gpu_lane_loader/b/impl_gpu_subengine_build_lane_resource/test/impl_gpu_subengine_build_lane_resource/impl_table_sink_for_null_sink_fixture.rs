#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::null_sink_fixture::NullSinkFixture;
use crate::b::region_handle::RegionHandle;
use crate::c::table_sink::TableSink;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;

impl TableSink for NullSinkFixture {
    fn write_visible(
        &self,
        _region: &RegionHandle,
        _bytes: &[u8],
    ) -> Result<(), String> {
        Ok(())
    }
}
