use crate::a::access_method::AccessMethod;
use crate::a::d_type::DType;
use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::e::lazy_index::tests::fake_index_manager_test::FakeIndexManagerTest;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::b::payload_index::PayloadIndex;
use crate::a::payload_ref::PayloadRef;
use crate::a::stamp::Stamp;
use crate::c::stamp_observer::StampObserver;
use crate::b::stamp_signal::StampSignal;
use std::default::Default;
use std::option::Option::None;
use std::option::Option;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

impl Index for FakeIndexManagerTest {
    fn access_methods(&self) -> &[AccessMethod] {
        &[]
    }

    fn delete(&self, _id: EntryId) -> Result<Option<Stamp>, IndexError> {
        Ok(None)
    }

    fn dtype(&self) -> DType {
        DType::F32
    }

    fn read(&self, _id: EntryId) -> PayloadIndex {
        PayloadIndex::default()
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
        Ok(Stamp(0))
    }
}
