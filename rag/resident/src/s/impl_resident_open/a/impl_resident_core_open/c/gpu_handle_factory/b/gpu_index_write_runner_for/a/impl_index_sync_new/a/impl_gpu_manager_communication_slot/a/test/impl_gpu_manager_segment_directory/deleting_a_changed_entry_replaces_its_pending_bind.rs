use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fake_services::FakeServices;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::k::gpu_services::GpuServices;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::r::impl_residency_backend_for_index_operations::a::reconcile_outcome::ReconcileOutcome;
use crate::d::reference_index::ReferenceIndex;
use crate::a::stamp::Stamp;
use crate::c::update::Update;
use crate::a::update_kind::UpdateKind;
use crate::d::update_queue::UpdateQueue;

#[test]
fn deleting_a_changed_entry_replaces_its_pending_bind() {
    let f = FixtureFixture::new();
    f.resident(2);
    f.put(1, 2, 50.0);
    f.manager.reconcile_iteration().unwrap();
    f.index.delete(EntryId(1)).unwrap();
    let outcome = f.manager.reconcile_iteration().unwrap().unwrap();
    assert_eq!(outcome.queued_unbinds, 1);
    assert_eq!(f.manager.pending_updates(), 1);
    let update = f.services.updates().get(EntryId(1)).unwrap();
    assert_eq!(update.kind, UpdateKind::Unbind);
}
