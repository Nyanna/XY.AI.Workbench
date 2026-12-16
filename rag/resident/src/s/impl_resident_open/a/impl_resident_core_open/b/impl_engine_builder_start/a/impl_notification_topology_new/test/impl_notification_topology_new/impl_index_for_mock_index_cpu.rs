use crate::a::access_method::AccessMethod::Range;
use crate::b::index_error::IndexError::Unsupported;
use crate::a::access_method::AccessMethod;
use crate::a::d_type_d::DTypeD;
use crate::a::entry_id::EntryId;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::mock_index_cpu::MockIndexCpu;
use crate::b::payload_index::PayloadIndex;
use crate::a::payload_ref::PayloadRef;
use crate::a::shared_bytes::SharedBytes;
use crate::a::stamp::Stamp;
use crate::c::stamp_observer::StampObserver;
use crate::b::stamp_signal::StampSignal;
use std::clone::Clone;
use std::convert::From;
use std::default::Default;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

impl Index for MockIndexCpu {
    fn access_methods(&self) -> &[AccessMethod] {
        &[]
    }

    fn delete(&self, _id: EntryId) -> Result<Option<Stamp>, IndexError> {
        Ok(None)
    }

    fn dtype(&self) -> DTypeD {
        DTypeD::F16
    }

    fn read(&self, id: EntryId) -> PayloadIndex {
        match self.rows.get(&id.0) {
            Some(bytes) => {
                PayloadIndex {
                    vector: SharedBytes::from(bytes.clone()),
                    meta: SharedBytes::default(),
                }
            }
            None => PayloadIndex::default(),
        }
    }

    fn stamp(&self, _id: EntryId) -> Option<Stamp> {
        None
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
        Err(Unsupported(Range))
    }
}
