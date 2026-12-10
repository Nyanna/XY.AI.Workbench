#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::l::inner_state::InnerState;
use crate::g::record::Record;
use crate::a::segment_id::SegmentId;
use crate::a::slot_kernel::SlotKernel;
use crate::b::slot_ref::SlotRef;
use crate::a::slot_states::SlotStates;
use crate::j::state_state::StateState;
use crate::a::lock::lock;
use std::cmp::PartialEq;
use std::iter::Iterator;

impl FixtureFixture {
    pub(crate) fn is_valid(&self, slot: SlotRef) -> bool {
        lock(&self.manager.inner.state)
            .records
            .iter()
            .find(|r| r.id == slot.segment)
            .is_some_and(|r| r.states.is_valid(slot.slot))
    }
}
