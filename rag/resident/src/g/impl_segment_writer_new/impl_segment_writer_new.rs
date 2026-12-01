use crate::a::addr::Addr;
use crate::c::segment_view::SegmentView;
use crate::f::segment_writer::SegmentWriter;
use crate::e::slot_assignment::SlotAssignment;
use crate::c::slot_error::SlotError;
use crate::a::slot_states::SlotStates;
use crate::d::write_error::WriteError;
use std::result::Result;
use std::sync::Arc;

impl SegmentWriter {
    pub(crate) fn new(
        view: SegmentView,
        device_base: Addr,
    ) -> Result<SegmentWriter, WriteError> {
        let states = Arc::new(SlotStates::new(&view));
        let assignment = Arc::new(SlotAssignment::fixed(&view, device_base)?);
        SegmentWriter::from_parts(view, states, assignment, 0, 1)
    }
}
