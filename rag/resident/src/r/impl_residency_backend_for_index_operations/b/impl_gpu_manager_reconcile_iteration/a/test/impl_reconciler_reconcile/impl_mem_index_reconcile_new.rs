#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_reconciler_reconcile::tests::mem_index_reconcile::MemIndexReconcile;
use crate::b::payload_index::PayloadIndex;
use crate::a::stamp::Stamp;
use crate::b::stamp_signal::StampSignal;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::Mutex;

impl MemIndexReconcile {
    pub(crate) fn new() -> Arc<MemIndexReconcile> {
        Arc::new(MemIndexReconcile {
            state: Mutex::new((0, BTreeMap::new())),
            signal: StampSignal::new(Stamp(0)),
        })
    }
}
