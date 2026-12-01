#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_reconciler_reconcile::tests::mem_index_reconcile::MemIndexReconcile;
use crate::e::reconciler::Reconciler;
use crate::b::reconciliation::Reconciliation;
use crate::d::residency_directory::ResidencyDirectory;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_reconciler_reconcile::tests::setup_reconcile::setupReconcile;

#[test]
fn reconcile_acknowledges_signal() {
    let (mem, idx) = setupReconcile();
    mem.put(1, 1);
    let mut r = Reconciler::new(&idx);
    assert!(! r.pending());
    let s = mem.put(2, 1);
    assert!(r.pending());
    let dir = ResidencyDirectory::new();
    let rec = r.reconcile(&dir).unwrap();
    assert_eq!(rec.watermark, s);
    assert!(! r.pending());
    let rec = r.reconcile(&dir).unwrap();
    assert_eq!(rec.watermark, s);
    let s3 = mem.put(3, 1);
    assert!(r.pending());
    assert_eq!(r.reconcile(& dir).unwrap().watermark, s3);
}
