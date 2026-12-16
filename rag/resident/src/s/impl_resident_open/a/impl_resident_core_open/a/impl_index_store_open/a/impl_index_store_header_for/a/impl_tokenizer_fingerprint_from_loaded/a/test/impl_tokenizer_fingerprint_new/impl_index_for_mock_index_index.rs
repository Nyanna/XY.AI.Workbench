use crate::a::access_method::AccessMethod;
use crate::b::byte_range::ByteRange;
use crate::a::d_type_d::DTypeD;
use crate::a::entry_id::EntryId;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::mock_index_index::MockIndexIndex;
use crate::b::payload_index::PayloadIndex;
use crate::a::payload_ref::PayloadRef;
use crate::a::shared_bytes::SharedBytes;
use crate::a::stamp::Stamp;
use crate::c::stamp_observer::StampObserver;
use crate::b::stamp_signal::StampSignal;
use crate::b::index_error::IndexError::Backend;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::convert::From;
use std::default::Default;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result;
use std::string::ToString;
use std::vec::Vec;

impl Index for MockIndexIndex {
    fn access_methods(&self) -> &[AccessMethod] {
        &self.methods
    }

    fn byte_ranges(
        &self,
        first: EntryId,
        last: EntryId,
    ) -> Result<Vec<ByteRange>, IndexError> {
        self.range_calls.lock().unwrap().push((first.0, last.0));
        self.ranges.clone()
    }

    fn delete(&self, _id: EntryId) -> Result<Option<Stamp>, IndexError> {
        Err(Backend("read only".to_string()))
    }

    fn dtype(&self) -> DTypeD {
        DTypeD::F32
    }

    fn read(&self, id: EntryId) -> PayloadIndex {
        if self.panic_on == Some(id.0) {
            panic!("read failure");
        }
        self.reads.lock().unwrap().push(id.0);
        match self.entries.get(&id.0) {
            Some((v, m)) => {
                PayloadIndex {
                    vector: SharedBytes::from(v.clone()),
                    meta: SharedBytes::from(m.clone()),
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
        Err(Backend("read only".to_string()))
    }
}
