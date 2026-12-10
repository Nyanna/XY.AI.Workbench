use crate::a::access_method::AccessMethod;
use crate::a::d_type::DType;
use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::a::impl_index_manager_with_observer::tests::fake_index_manager::FakeIndexManager;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::b::payload_index::PayloadIndex;
use crate::a::payload_ref::PayloadRef;
use crate::a::stamp::Stamp;
use crate::c::stamp_observer::StampObserver;
use crate::b::stamp_signal::StampSignal;
use std::default::Default;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

impl Index for FakeIndexManager {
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

    fn stamp(&self, id: EntryId) -> Option<Stamp> {
        (id.0 < self.entries as u64).then_some(Stamp(id.0 + 1))
    }

    fn stamps(&self) -> Vec<(EntryId, Stamp)> {
        (0..self.entries as u64).map(|i| (EntryId(i), Stamp(i + 1))).collect()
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
