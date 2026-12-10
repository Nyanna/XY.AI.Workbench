use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::r::impl_residency_backend_for_index_operations::a::gap_report_types::GapReportTypes;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::r::impl_residency_backend_for_index_operations::a::reconcile_outcome::ReconcileOutcome;
use crate::b::reconciliation::Reconciliation;
use crate::d::reference_index::ReferenceIndex;
use crate::b::slot_ref::SlotRef;
use crate::a::stamp::Stamp;
use std::option::Option::Some;

#[test]
fn deleted_entries_are_unbound_and_hidden_in_the_gap() {
    let f = FixtureFixture::new();
    f.resident(3);
    let old = f.manager.slot_of(EntryId(2)).unwrap();
    f.index.delete(EntryId(2)).unwrap();
    let outcome = f.manager.reconcile_iteration().unwrap().unwrap();
    assert_eq!(outcome.reconciliation.removed, vec![EntryId(2)]);
    assert_eq!(outcome.queued_unbinds, 1);
    assert_eq!(f.manager.pending_updates(), 1);
    assert_eq!(f.manager.slot_of(EntryId(2)), Some(old));
    assert_eq!(f.manager.run_gap().slots_hidden, 0);
    assert!(f.is_valid(old));
    f.apply();
    assert!(f.manager.slot_of(EntryId(2)).is_none());
    assert!(f.is_valid(old));
    assert_eq!(f.manager.run_gap().slots_hidden, 1);
    assert!(! f.is_valid(old));
    assert!(f.manager.slot_of(EntryId(1)).is_some());
}
