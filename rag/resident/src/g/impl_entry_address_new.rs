use crate::b::map_error::MapError::RangeOverflow;
use crate::a::addr::Addr;
use crate::f::entry_address::EntryAddress;
use crate::b::map_error::MapError;
use crate::b::region_handle::RegionHandle;
use crate::a::segment_id::SegmentId;
use crate::c::segment_view::SegmentView;
use crate::e::slot_assignment::SlotAssignment;
use crate::a::slot_states::SlotStates;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;

impl EntryAddress {
    pub(crate) fn new(
        id: SegmentId,
        view: SegmentView,
        device_base: Addr,
        states: Arc<SlotStates>,
        assignment: Arc<SlotAssignment>,
    ) -> Result<EntryAddress, MapError> {
        let start = view.region().offset();
        let end = start.checked_add(view.total_bytes()).ok_or(RangeOverflow)?;
        Ok(EntryAddress {
            id,
            view,
            device_base,
            states,
            assignment,
            range: start..end,
        })
    }
}
