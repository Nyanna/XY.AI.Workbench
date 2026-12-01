use crate::a::addr::Addr;
use crate::a::segment_id::SegmentId;
use crate::c::segment_view::SegmentView;
use crate::e::slot_assignment::SlotAssignment;
use crate::a::slot_states::SlotStates;
use std::clone::Clone;
use std::ops::Range;
use std::sync::Arc;

/// One segment of the map; cheap to clone.
#[derive(Clone)]
pub(crate) struct EntryAddress {
    pub(crate) id: SegmentId,
    pub(crate) view: SegmentView,
    pub(crate) device_base: Addr,
    pub(crate) states: Arc<SlotStates>,
    pub(crate) assignment: Arc<SlotAssignment>,
    pub(crate) range: Range<u64>,
}
