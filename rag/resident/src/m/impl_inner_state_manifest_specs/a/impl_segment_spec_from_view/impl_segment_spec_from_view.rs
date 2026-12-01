use crate::a::addr::Addr;
use crate::b::descriptor::Descriptor;
use crate::a::generation::Generation;
use crate::b::region_handle::RegionHandle;
use crate::a::segment_id::SegmentId;
use crate::c::segment_spec::SegmentSpec;
use crate::c::segment_view::SegmentView;
use crate::c::slot_error::SlotError;
use std::result::Result::Ok;
use std::result::Result;

impl SegmentSpec {
    pub(crate) fn from_view(
        id: SegmentId,
        view: &SegmentView,
        device_base: Addr,
    ) -> Result<SegmentSpec, SlotError> {
        let desc = view.descriptor(device_base)?;
        Ok(SegmentSpec {
            id,
            generation: view.generation(),
            region: view.region(),
            start: desc.start,
            slot_count: desc.slot_count,
            slot_stride: desc.stride,
            bytes: view.total_bytes(),
        })
    }
}
