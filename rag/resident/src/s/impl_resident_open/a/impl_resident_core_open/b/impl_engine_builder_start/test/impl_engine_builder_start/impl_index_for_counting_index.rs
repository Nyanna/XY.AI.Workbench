use crate::a::access_method::AccessMethod;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::counting_index::CountingIndex;
use crate::a::d_type::DType;
use crate::a::entry_id::EntryId;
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

impl Index for CountingIndex {
    fn access_methods(&self) -> &[AccessMethod] {
        self.hit();
        &[]
    }

    fn delete(&self, _id: EntryId) -> Result<Option<Stamp>, IndexError> {
        self.hit();
        Ok(None)
    }

    fn dtype(&self) -> DType {
        self.hit();
        DType::F32
    }

    fn read(&self, _id: EntryId) -> PayloadIndex {
        self.hit();
        PayloadIndex::default()
    }

    fn stamp(&self, _id: EntryId) -> Option<Stamp> {
        self.hit();
        None
    }

    fn stamps(&self) -> Vec<(EntryId, Stamp)> {
        self.hit();
        Vec::new()
    }

    fn subscribe(&self) -> StampObserver {
        self.hit();
        self.signal.observer()
    }

    fn write(
        &self,
        _id: EntryId,
        _payload: PayloadRef<'_>,
    ) -> Result<Stamp, IndexError> {
        self.hit();
        Ok(Stamp(0))
    }
}
