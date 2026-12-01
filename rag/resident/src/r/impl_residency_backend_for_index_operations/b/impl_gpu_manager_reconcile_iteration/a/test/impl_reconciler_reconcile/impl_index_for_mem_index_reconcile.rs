use crate::a::access_method::AccessMethod;
use crate::a::d_type::DType;
use crate::a::entry_id::EntryId;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_reconciler_reconcile::tests::mem_index_reconcile::MemIndexReconcile;
use crate::b::payload_index::PayloadIndex;
use crate::a::payload_ref::PayloadRef;
use crate::a::stamp::Stamp;
use crate::c::stamp_observer::StampObserver;
use crate::b::stamp_signal::StampSignal;
use std::clone::Clone;
use std::iter::Iterator;
use std::option::Option;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

impl Index for MemIndexReconcile {
    fn access_methods(&self) -> &[AccessMethod] {
        &[]
    }

    fn delete(&self, id: EntryId) -> Result<Option<Stamp>, IndexError> {
        Ok(self.del(id.0))
    }

    fn dtype(&self) -> DType {
        DType::F32
    }

    fn read(&self, id: EntryId) -> PayloadIndex {
        let st = self.state.lock().unwrap();
        st.1.get(&id.0).map(|e| e.1.clone()).unwrap_or_default()
    }

    fn stamp(&self, id: EntryId) -> Option<Stamp> {
        self.state.lock().unwrap().1.get(&id.0).map(|e| e.0)
    }

    fn stamps(&self) -> Vec<(EntryId, Stamp)> {
        let st = self.state.lock().unwrap();
        st.1.iter().map(|(k, v)| (EntryId(*k), v.0)).collect()
    }

    fn subscribe(&self) -> StampObserver {
        self.signal.observer()
    }

    fn write(&self, id: EntryId, payload: PayloadRef<'_>) -> Result<Stamp, IndexError> {
        Ok(self.put(id.0, payload.vector.first().copied().unwrap_or(0)))
    }
}
