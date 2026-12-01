use crate::a::addr::Addr;
use crate::c::loaded_binding::LoadedBinding;
use crate::c::segment::Segment;
use crate::c::segment_view::SegmentView;
use crate::f::segment_writer::SegmentWriter;
use crate::e::slot_assignment::SlotAssignment;
use crate::a::slot_states::SlotStates;
use std::option::Option;
use std::sync::Arc;
use std::vec::Vec;

/// A filled segment that is not yet visible to readers.
pub(crate) struct LoadedSegmentTypes {
    pub(crate) segment: Segment,
    pub(crate) view: SegmentView,
    pub(crate) device_base: Addr,
    pub(crate) states: Arc<SlotStates>,
    pub(crate) assignment: Arc<SlotAssignment>,
    pub(crate) bindings: Vec<LoadedBinding>,
    /// Kept so that later slots can be appended; `None` for read-only segments.
    pub(crate) writer: Option<Arc<SegmentWriter>>,
}
