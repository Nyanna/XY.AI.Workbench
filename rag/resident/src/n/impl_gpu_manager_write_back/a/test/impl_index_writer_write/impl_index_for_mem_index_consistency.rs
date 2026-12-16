use crate::a::access_method::AccessMethod;
use crate::a::d_type_d::DTypeD;
use crate::a::entry_id::EntryId;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::n::impl_gpu_manager_write_back::a::impl_index_writer_write::tests::mem_index_consistency::MemIndexConsistency;
use crate::b::payload_index::PayloadIndex;
use crate::a::payload_ref::PayloadRef;
use crate::a::shared_bytes::SharedBytes;
use crate::a::stamp::Stamp;
use crate::c::stamp_observer::StampObserver;
use crate::b::stamp_signal::StampSignal;
use crate::b::index_error::IndexError::InvalidVectorLength;
use std::clone::Clone;
use std::convert::Into;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

impl Index for MemIndexConsistency {
    fn access_methods(&self) -> &[AccessMethod] {
        &[]
    }

    fn delete(&self, id: EntryId) -> Result<Option<Stamp>, IndexError> {
        let mut g = self.state.lock().unwrap();
        if g.1.remove(&id.0).is_none() {
            return Ok(None);
        }
        g.0 += 1;
        let stamp = Stamp(g.0);
        self.signal.publish(stamp);
        Ok(Some(stamp))
    }

    fn dtype(&self) -> DTypeD {
        DTypeD::F32
    }

    fn read(&self, id: EntryId) -> PayloadIndex {
        self.state.lock().unwrap().1.get(&id.0).map(|e| e.1.clone()).unwrap_or_default()
    }

    fn stamp(&self, id: EntryId) -> Option<Stamp> {
        self.state.lock().unwrap().1.get(&id.0).map(|e| e.0)
    }

    fn stamps(&self) -> Vec<(EntryId, Stamp)> {
        let g = self.state.lock().unwrap();
        g.1.iter().map(|(k, v)| (EntryId(*k), v.0)).collect()
    }

    fn subscribe(&self) -> StampObserver {
        self.signal.observer()
    }

    fn write(&self, id: EntryId, p: PayloadRef<'_>) -> Result<Stamp, IndexError> {
        let elem = self.dtype().size_in_bytes();
        if p.vector.len() % elem != 0 {
            return Err(InvalidVectorLength {
                len: p.vector.len(),
                elem_size: elem,
            });
        }
        let mut g = self.state.lock().unwrap();
        g.0 += 1;
        let stamp = Stamp(g.0);
        let payload = PayloadIndex {
            vector: p.vector.into(),
            meta: p.meta.into(),
        };
        g.1.insert(id.0, (stamp, payload));
        self.signal.publish(stamp);
        Ok(stamp)
    }
}
