use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fake_services::FakeServices;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::r::impl_residency_backend_for_index_operations::a::reconcile_outcome::ReconcileOutcome;
use crate::b::slot_ref::SlotRef;
use crate::a::stamp::Stamp;
use std::option::Option::Some;
use std::sync::atomic::Ordering;

#[test]
fn failed_reloads_leave_the_directory_unchanged() {
    let f = FixtureFixture::new();
    f.resident(2);
    let old = f.manager.slot_of(EntryId(1)).unwrap();
    f.put(1, 2, 50.0);
    f.services.fail_visible.store(true, Ordering::SeqCst);
    let outcome = f.manager.reconcile_iteration().unwrap().unwrap();
    assert_eq!((outcome.failed, outcome.reloaded), (1, 0));
    assert_eq!(f.manager.slot_of(EntryId(1)), Some(old));
    assert_eq!(f.manager.pending_updates(), 0);
    f.services.fail_visible.store(false, Ordering::SeqCst);
    let outcome = f.manager.reconcile_iteration().unwrap().unwrap();
    assert_eq!((outcome.failed, outcome.reloaded), (0, 1));
}
