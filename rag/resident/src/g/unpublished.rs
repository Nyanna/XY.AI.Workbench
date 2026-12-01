use crate::a::addr::Addr;
use crate::c::loaded_binding::LoadedBinding;
use crate::c::segment::Segment;
use crate::c::segment_view::SegmentView;
use crate::f::segment_writer::SegmentWriter;
use crate::e::slot_assignment::SlotAssignment;
use crate::a::slot_states::SlotStates;
use std::sync::Arc;
use std::vec::Vec;

/// A segment that is being filled and not yet reported.
pub(crate) struct Unpublished {
    pub(crate) segment: Segment,
    pub(crate) view: SegmentView,
    pub(crate) device_base: Addr,
    pub(crate) states: Arc<SlotStates>,
    pub(crate) assignment: Arc<SlotAssignment>,
    pub(crate) writer: Arc<SegmentWriter>,
    pub(crate) first_slot: u32,
    pub(crate) bindings: Vec<LoadedBinding>,
}
