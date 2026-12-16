use crate::a::d_type_d::DTypeD;
use crate::a::generation::Generation;
use crate::b::region_handle::RegionHandle;
use crate::c::segment_view::SegmentView;
use crate::a::slot_class::SlotClass;
use crate::c::slot_error::SlotError;
use crate::d::slot_size::slot_size;
use crate::c::slot_error::SlotError::RegionTooSmall;
use std::convert::From;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl SegmentView {
    pub(crate) fn new(
        region: RegionHandle,
        slot_count: u32,
        class: SlotClass,
        dim: u32,
        dtype: DTypeD,
        generation: Generation,
    ) -> Result<SegmentView, SlotError> {
        let slot_bytes = slot_size(class, dim, dtype)?;
        let needed = u64::from(slot_count) * u64::from(slot_bytes);
        let available = region.len();
        if needed > available {
            return Err(RegionTooSmall {
                needed,
                available,
            });
        }
        Ok(SegmentView {
            region,
            slot_count,
            class,
            dim,
            dtype,
            generation,
            slot_bytes,
        })
    }
}
