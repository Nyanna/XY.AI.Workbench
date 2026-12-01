use crate::a::addr::Addr;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::fake_services::FakeServices;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::l::inner_state::InnerState;
use crate::g::record::Record;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::slot_bytes_fixture::SLOT_BYTESFixture;
use crate::a::segment_id::SegmentId;
use crate::e::slot_assignment::SlotAssignment;
use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;
use crate::b::slot_ref::SlotRef;
use crate::j::state_state::StateState;
use crate::a::lock::lock;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::vec::Vec;

impl FixtureFixture {
    /// Content of a published slot as the device sees it.
    pub(crate) fn device_bytes(&self, slot: SlotRef) -> Vec<u8> {
        let addr = {
            let state = lock(&self.manager.inner.state);
            let record = state.records.iter().find(|r| r.id == slot.segment).unwrap();
            record.assignment.device_addr(slot.slot).unwrap()
        };
        self.services.read_device(addr.0, SLOT_BYTESFixture as usize)
    }
}
