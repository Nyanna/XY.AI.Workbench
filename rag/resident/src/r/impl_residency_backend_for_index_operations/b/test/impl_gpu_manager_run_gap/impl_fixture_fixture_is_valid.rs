#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::fixture_fixture::FixtureFixture;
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
