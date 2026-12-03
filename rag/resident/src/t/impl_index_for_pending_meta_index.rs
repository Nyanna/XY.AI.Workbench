use crate::a::access_method::AccessMethod;
use crate::a::cell_id::CellId;
use crate::a::d_type::DType;
use crate::a::entry_id::EntryId;
use crate::a::lock::lock;
use crate::a::node_id::NodeId;
use crate::a::payload_ref::PayloadRef;
use crate::a::stamp::Stamp;
use crate::b::byte_range::ByteRange;
use crate::b::index_error::IndexError;
use crate::b::payload_index::PayloadIndex;
use crate::b::summary_index::SummaryIndex;
use crate::c::stamp_observer::StampObserver;
use crate::d::index::Index;
use crate::t::pending_meta_index::PendingMetaIndex;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::vec::Vec;

impl Index for PendingMetaIndex {
    fn access_methods(&self) -> &[AccessMethod] {
        self.store.store.access_methods()
    }

    fn byte_ranges(&self, first: EntryId, last: EntryId) -> Result<Vec<ByteRange>, IndexError> {
        self.store.store.byte_ranges(first, last)
    }

    fn cell_entries(&self, cell: CellId) -> Result<Vec<EntryId>, IndexError> {
        self.store.store.cell_entries(cell)
    }

    fn children(&self, node: NodeId) -> Result<Vec<NodeId>, IndexError> {
        self.store.store.children(node)
    }

    fn delete(&self, id: EntryId) -> Result<Option<Stamp>, IndexError> {
        self.store.store.delete(id)
    }

    fn dtype(&self) -> DType {
        self.store.store.dtype()
    }

    fn read(&self, id: EntryId) -> PayloadIndex {
        self.store.store.read(id)
    }

    fn root(&self) -> Result<NodeId, IndexError> {
        self.store.store.root()
    }

    fn stamp(&self, id: EntryId) -> Option<Stamp> {
        self.store.store.stamp(id)
    }

    fn stamps(&self) -> Vec<(EntryId, Stamp)> {
        self.store.store.stamps()
    }

    fn subscribe(&self) -> StampObserver {
        self.store.store.subscribe()
    }

    fn summary(&self, node: NodeId) -> Result<SummaryIndex, IndexError> {
        self.store.store.summary(node)
    }

    fn write(&self, id: EntryId, payload: PayloadRef<'_>) -> Result<Stamp, IndexError> {
        let announced = lock(&self.metas).remove(&id);
        let Some(meta) = announced else {
            return self.store.store.write(id, payload);
        };
        match self.store.upsert(id, payload.vector, &meta) {
            Ok(stamp) => Ok(stamp),
            Err(e) => {
                lock(&self.metas).insert(id, meta);
                Err(IndexError::Backend(e.to_string()))
            }
        }
    }

    fn write_many(
        &self,
        items: &[(EntryId, PayloadRef<'_>)],
    ) -> Result<Vec<(EntryId, Stamp)>, IndexError> {
        items.iter().map(|(id, payload)| Ok((*id, self.write(*id, *payload)?))).collect()
    }
}

#[cfg(test)]
#[path = "test/impl_index_for_pending_meta_index.rs"]
mod tests;
