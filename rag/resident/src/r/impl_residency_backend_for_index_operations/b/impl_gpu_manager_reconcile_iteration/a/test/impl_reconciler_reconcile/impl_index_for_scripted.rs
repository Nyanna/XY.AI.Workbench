use crate::a::access_method::AccessMethod;
use crate::a::d_type::DTypeD;
use crate::a::entry_id::EntryId;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::b::payload_index::PayloadIndex;
use crate::a::payload_ref::PayloadRef;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_reconciler_reconcile::tests::scripted::Scripted;
use crate::a::shared_bytes::SharedBytes;
use crate::a::stamp::Stamp;
use crate::c::stamp_observer::StampObserver;
use crate::b::stamp_signal::StampSignal;
use std::convert::Into;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::atomic::Ordering;
use std::vec::Vec;
use crate::b::index_error::IndexError::NotFound;
use std::sync::atomic::Ordering::SeqCst;

impl Index for Scripted {
    fn access_methods(&self) -> &[AccessMethod] {
        &[]
    }

    fn delete(&self, _id: EntryId) -> Result<Option<Stamp>, IndexError> {
        Ok(None)
    }

    fn dtype(&self) -> DTypeD {
        DTypeD::F32
    }

    fn read(&self, _id: EntryId) -> PayloadIndex {
        self.log.lock().unwrap().push("read");
        let n = self.reads.fetch_add(1, SeqCst) + 1;
        PayloadIndex {
            vector: vec![n].into(),
            meta: Vec::new().into(),
        }
    }

    fn stamp(&self, _id: EntryId) -> Option<Stamp> {
        self.log.lock().unwrap().push("stamp");
        let mut s = self.script.lock().unwrap();
        if let Some(next) = s.0.pop_front() {
            s.1 = next;
        }
        s.1
    }

    fn stamps(&self) -> Vec<(EntryId, Stamp)> {
        Vec::new()
    }

    fn subscribe(&self) -> StampObserver {
        self.signal.observer()
    }

    fn write(
        &self,
        _id: EntryId,
        _payload: PayloadRef<'_>,
    ) -> Result<Stamp, IndexError> {
        Err(NotFound)
    }
}
