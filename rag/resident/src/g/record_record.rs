use crate::a::addr::Addr;
use crate::c::segment::Segment;
use crate::a::segment_id::SegmentId;
use crate::c::segment_view::SegmentView;
use crate::f::segment_writer::SegmentWriter;
use crate::e::slot_assignment::SlotAssignment;
use crate::a::slot_states::SlotStates;
use std::option::Option;
use std::sync::Arc;

/// A published segment.
pub(crate) struct RecordRecord {
    pub(crate) id: SegmentId,
    pub(crate) segment: Segment,
    pub(crate) view: SegmentView,
    pub(crate) device_base: Addr,
    pub(crate) states: Arc<SlotStates>,
    pub(crate) assignment: Arc<SlotAssignment>,
    pub(crate) writer: Option<Arc<SegmentWriter>>,
    /// Permanent; global slot = `first_slot + slot`.
    pub(crate) first_slot: u32,
}
