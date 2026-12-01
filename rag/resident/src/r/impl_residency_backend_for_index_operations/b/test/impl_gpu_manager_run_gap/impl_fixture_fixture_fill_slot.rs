use crate::a::centroid_id::CentroidId;
use crate::a::entry_id::EntryId;
use crate::b::entry_ref::EntryRef;
use crate::d::event::Event;
use crate::b::event_signal::EventSignal;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::l::inner_state::InnerState;
use crate::g::record::Record;
use crate::c::reservation::Reservation;
use crate::a::segment_id::SegmentId;
use crate::f::segment_writer::SegmentWriter;
use crate::a::slot_kernel::SlotKernel;
use crate::b::slot_ref::SlotRef;
use crate::j::state_state::StateState;
use crate::d::write_error::WriteError;
use crate::a::lock::lock;
use std::option::Option::None;

impl FixtureFixture {
    /// Commits a slot for `id` in the first published segment, like the kernel does.
    pub(crate) fn fill_slot(&self, id: u64) -> SlotRef {
        let state = lock(&self.manager.inner.state);
        let record = state.records.first().unwrap();
        let writer = record.writer.as_ref().unwrap();
        let entry = EntryRef {
            entry: EntryId(id),
            section: 0,
        };
        let reservation = writer.reserve(entry, 1, None).unwrap();
        let (event, signal) = Event::cpu();
        signal.signal();
        writer.commit(&reservation, &event).unwrap();
        SlotRef {
            segment: record.id,
            slot: reservation.slot,
        }
    }
}
