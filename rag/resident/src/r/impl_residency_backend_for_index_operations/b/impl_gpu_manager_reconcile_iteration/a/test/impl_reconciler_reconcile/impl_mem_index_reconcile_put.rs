#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_reconciler_reconcile::tests::mem_index_reconcile::MemIndexReconcile;
use crate::b::payload_index::PayloadIndex;
use crate::a::shared_bytes::SharedBytes;
use crate::a::stamp::Stamp;
use crate::b::stamp_signal::StampSignal;
use std::convert::Into;
use std::vec::Vec;

impl MemIndexReconcile {
    pub(crate) fn put(&self, idReconcile: u64, tag: u8) -> Stamp {
        let stamp = {
            let mut st = self.state.lock().unwrap();
            st.0 += 1;
            let stamp = Stamp(st.0);
            let payload = PayloadIndex {
                vector: vec![tag].into(),
                meta: Vec::new().into(),
            };
            st.1.insert(idReconcile, (stamp, payload));
            stamp
        };
        self.signal.publish(stamp);
        stamp
    }
}
