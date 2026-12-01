use crate::c::loaded_entry::LoadedEntry;
use crate::e::reconciler::Reconciler;
use crate::b::reconciliation::Reconciliation;
use crate::d::residency_directory::ResidencyDirectory;
#[cfg(test)]
use crate::e::reconciler::tests::assert_send_sync_reconcile::assert_send_syncReconcile;

#[test]
fn types_are_send_syncReconcile() {
    assert_send_syncReconcile::<ResidencyDirectory>();
    assert_send_syncReconcile::<Reconciler>();
    assert_send_syncReconcile::<Reconciliation>();
    assert_send_syncReconcile::<LoadedEntry>();
}
