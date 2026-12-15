use crate::a::addr::Addr;
use crate::d::addr_layout::AddrLayout;
use crate::a::addr_layout_error::AddrLayoutError;
use crate::c::bindings::Bindings;
use crate::a::fixed_layout::FixedLayout;
use crate::b::region_handle::RegionHandle;
use crate::c::segment_view::SegmentView;
use crate::e::slot_assignment::SlotAssignment;
use crate::c::slot_error::SlotError;
use std::default::Default;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::RwLock;
use crate::d::addr_layout::AddrLayout::Fixed;

impl SlotAssignment {
    pub(crate) fn fixed(
        view: &SegmentView,
        device_base: Addr,
    ) -> Result<SlotAssignment, SlotError> {
        let layout = FixedLayout::new(
            device_base.0,
            view.slot_bytes(),
            view.slot_count(),
        )?;
        Ok(SlotAssignment {
            bindings: RwLock::new(Bindings::default()),
            layout: Fixed(layout),
            region: view.region(),
            device_base,
            slot_count: view.slot_count(),
        })
    }
}
