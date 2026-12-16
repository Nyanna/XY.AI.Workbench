use crate::a::access_method::AccessMethod;
use crate::a::d_type_d::DTypeD;
use crate::a::entry_id::EntryId;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::b::payload_index::PayloadIndex;
use crate::a::payload_ref::PayloadRef;
use crate::d::reference_index::ReferenceIndex;
use crate::a::shared_bytes::SharedBytes;
use crate::a::stamp::Stamp;
use crate::c::stamp_observer::StampObserver;
use crate::b::stamp_signal::StampSignal;
use crate::b::index_error::IndexError::InvalidVectorLength;
use std::clone::Clone;
use std::convert::From;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;
use std::vec::Vec;

impl Index for ReferenceIndex {
    fn access_methods(&self) -> &[AccessMethod] {
        &[]
    }

    fn delete(&self, id: EntryId) -> Result<Option<Stamp>, IndexError> {
        let _writer = self.writer.lock().unwrap_or_else(|e| e.into_inner());
        if !self.read_map().contains_key(&id) {
            return Ok(None);
        }
        let stamp = self.next_stamp()?;
        {
            let mut map = self.write_map();
            map.remove(&id);
        }
        self.signal.publish(stamp);
        Ok(Some(stamp))
    }

    fn dtype(&self) -> DTypeD {
        self.dtype
    }

    fn read(&self, id: EntryId) -> PayloadIndex {
        self.read_map().get(&id).map(|(_, payload)| payload.clone()).unwrap_or_default()
    }

    fn stamp(&self, id: EntryId) -> Option<Stamp> {
        self.read_map().get(&id).map(|(stamp, _)| *stamp)
    }

    fn stamps(&self) -> Vec<(EntryId, Stamp)> {
        self.read_map().iter().map(|(id, (stamp, _))| (*id, *stamp)).collect()
    }

    fn subscribe(&self) -> StampObserver {
        self.signal.observer()
    }

    fn write(&self, id: EntryId, payload: PayloadRef<'_>) -> Result<Stamp, IndexError> {
        let elem_size = self.dtype.size_in_bytes();
        if payload.vector.len() % elem_size != 0 {
            return Err(InvalidVectorLength {
                len: payload.vector.len(),
                elem_size,
            });
        }
        let _writer = self.writer.lock().unwrap_or_else(|e| e.into_inner());
        let stamp = self.next_stamp()?;
        let stored = PayloadIndex {
            vector: SharedBytes(Arc::from(payload.vector)),
            meta: SharedBytes(Arc::from(payload.meta)),
        };
        {
            let mut map = self.write_map();
            map.insert(id, (stamp, stored));
        }
        self.signal.publish(stamp);
        Ok(stamp)
    }
}
