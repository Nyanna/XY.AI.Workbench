#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_reconciler_reconcile::tests::mem_index_reconcile::MemIndexReconcile;
use crate::b::payload_index::PayloadIndex;
use crate::a::stamp::Stamp;
use crate::b::stamp_signal::StampSignal;
use std::option::Option::Some;
use std::option::Option;

impl MemIndexReconcile {
    pub(crate) fn del(&self, id: u64) -> Option<Stamp> {
        let stamp = {
            let mut st = self.state.lock().unwrap();
            st.1.remove(&id)?;
            st.0 += 1;
            Stamp(st.0)
        };
        self.signal.publish(stamp);
        Some(stamp)
    }
}
