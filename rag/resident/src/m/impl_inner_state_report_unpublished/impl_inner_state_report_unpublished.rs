use std::mem::take;
use crate::a::addr::Addr;
use crate::l::inner_state::InnerState;
use crate::c::loaded_binding::LoadedBinding;
use crate::h::loaded_queue::LoadedQueue;
use crate::g::loaded_segment_types::LoadedSegmentTypes;
use crate::b::region_handle::RegionHandle;
use crate::c::segment::Segment;
use crate::c::segment_view::SegmentView;
use crate::f::segment_writer::SegmentWriter;
use crate::e::slot_assignment::SlotAssignment;
use crate::a::slot_states::SlotStates;
use crate::j::state_state::StateState;
use crate::g::unpublished::Unpublished;
use crate::a::lock::lock;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::option::Option::Some;
use std::vec::Vec;

impl InnerState {
    /// Reports every unpublished segment with a committed slot to the queue; they are closed
    /// for new slots until published. Returns their number.
    pub(crate) fn report_unpublished(&self) -> usize {
        let ready = {
            let mut state = lock(&self.state);
            let (ready, open): (Vec<_>, Vec<_>) = take(&mut state.unpublished)
                .into_iter()
                .partition(|u| !u.bindings.is_empty() || u.states.valid_count() > 0);
            state.unpublished = open;
            for segment in &ready {
                state.first_slots.insert(segment.segment.region, segment.first_slot);
            }
            ready
        };
        let count = ready.len();
        for open in ready {
            self.queue
                .report(LoadedSegmentTypes {
                    segment: open.segment,
                    view: open.view,
                    device_base: open.device_base,
                    states: open.states,
                    assignment: open.assignment,
                    bindings: open.bindings,
                    writer: Some(open.writer),
                });
        }
        count
    }
}
