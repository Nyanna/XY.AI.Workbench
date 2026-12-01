use crate::d::index::Index;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_reconciler_reconcile::tests::mem_index_reconcile::MemIndexReconcile;
use std::clone::Clone;
use std::sync::Arc;

pub(crate) fn setupReconcile() -> (Arc<MemIndexReconcile>, Arc<dyn Index>) {
    let mem = MemIndexReconcile::new();
    let idx: Arc<dyn Index> = mem.clone();
    (mem, idx)
}
