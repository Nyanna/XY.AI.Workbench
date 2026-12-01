use crate::e::slot_assignment::SlotAssignment;
use crate::a::slot_states::SlotStates;
use std::clone::Clone;
use std::sync::Arc;

/// Slot assignment and valid bits of one segment.
#[derive(Clone)]
pub(crate) struct SegmentBinding {
    pub(crate) assignment: Arc<SlotAssignment>,
    pub(crate) states: Arc<SlotStates>,
}
