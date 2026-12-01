use crate::a::access_method::AccessMethod;
use crate::a::d_type::DType;
use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::flaky_index::FlakyIndex;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::b::payload_index::PayloadIndex;
use crate::a::payload_ref::PayloadRef;
use crate::d::reference_index::ReferenceIndex;
use crate::a::stamp::Stamp;
use crate::c::stamp_observer::StampObserver;
use std::convert::Into;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result;
use std::vec::Vec;

impl Index for FlakyIndex {
    fn access_methods(&self) -> &[AccessMethod] {
        self.inner.access_methods()
    }

    fn delete(&self, id: EntryId) -> Result<Option<Stamp>, IndexError> {
        self.inner.delete(id)
    }

    fn dtype(&self) -> DType {
        self.inner.dtype()
    }

    fn read(&self, id: EntryId) -> PayloadIndex {
        self.inner.read(id)
    }

    fn stamp(&self, id: EntryId) -> Option<Stamp> {
        self.inner.stamp(id)
    }

    fn stamps(&self) -> Vec<(EntryId, Stamp)> {
        self.inner.stamps()
    }

    fn subscribe(&self) -> StampObserver {
        self.inner.subscribe()
    }

    fn write(&self, id: EntryId, payload: PayloadRef<'_>) -> Result<Stamp, IndexError> {
        if self.failing.lock().unwrap().contains(&id) {
            return Err(IndexError::Backend("down".into()));
        }
        self.inner.write(id, payload)
    }
}
