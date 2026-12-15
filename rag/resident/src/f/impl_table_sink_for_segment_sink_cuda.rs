use crate::a::arena_kind::ArenaKind;
use crate::c::device_region::DeviceRegion;
use crate::b::device_state::DeviceState;
use crate::b::region_handle::RegionHandle;
use crate::e::segment_sink_cuda::SegmentSinkCuda;
use crate::c::table_sink::TableSink;
use crate::e::device_region_fn::device_region;
use std::result::Result::Err;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use crate::a::arena_kind::ArenaKind::IndexSegments;

impl TableSink for SegmentSinkCuda {
    fn write_visible(&self, region: &RegionHandle, bytes: &[u8]) -> Result<(), String> {
        let arena = device_region(
            &self.regions,
            self.ordinal,
            IndexSegments,
        )?;
        let end = region.offset().checked_add(bytes.len() as u64);
        if end.is_none_or(|e| e > arena.len as u64) {
            return Err("table write beyond the IndexSegments arena".to_string());
        }
        self.state.copy_in(arena.dev + region.offset(), bytes)
    }
}
