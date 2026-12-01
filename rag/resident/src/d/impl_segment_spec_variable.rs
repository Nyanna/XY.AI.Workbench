use crate::a::addr::Addr;
use crate::a::generation::Generation;
use crate::b::region_handle::RegionHandle;
use crate::a::segment_id::SegmentId;
use crate::c::segment_spec::SegmentSpec;

impl SegmentSpec {
    pub(crate) fn variable(
        id: SegmentId,
        generation: Generation,
        region: RegionHandle,
        start: Addr,
        slot_count: u32,
    ) -> SegmentSpec {
        SegmentSpec {
            id,
            generation,
            region,
            start,
            slot_count,
            slot_stride: 0,
            bytes: region.len(),
        }
    }
}
