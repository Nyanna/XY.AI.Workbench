use crate::a::addr::Addr;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::dim_fixture::DIMFixture;
use crate::f::ensure_report::EnsureReport;
use crate::c::entry_set::EntrySet;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fake_services::FakeServices;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::h::loaded_queue::LoadedQueue;
use crate::g::loaded_segment_types::LoadedSegmentTypes;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::slot_bytes_fixture::SLOT_BYTESFixture;
use crate::e::slot_assignment::SlotAssignment;
use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;
use crate::a::slot_meta::SlotMeta;
use crate::a::slot_states::SlotStates;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::set::set;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::vector_fixture::vectorFixture;

#[test]
fn short_entries_are_padded_with_the_mask_value() {
    let f = FixtureFixture::new();
    f.put(1, 1, 5.0);
    f.manager.ensure(&set(&[1])).unwrap();
    let seg = f.queue.drain().pop().unwrap();
    let addr = seg.assignment.device_addr(SlotKernel(0)).unwrap();
    let mut expected = vectorFixture(1, 5.0);
    for _ in 0..DIMFixture {
        expected.extend_from_slice(&(-10_000.0f32).to_le_bytes());
    }
    assert_eq!(f.services.read_device(addr.0, SLOT_BYTESFixture as usize), expected);
    assert_eq!(seg.states.meta(SlotKernel(0)).unwrap().tokens, 1);
}
