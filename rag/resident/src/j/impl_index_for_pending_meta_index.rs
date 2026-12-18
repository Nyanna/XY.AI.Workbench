use crate::a::access_method::AccessMethod;
use crate::b::byte_range::ByteRange;
use crate::a::cell_id::CellId;
use crate::a::chunk_meta::ChunkMeta;
use crate::a::d_type_d::DTypeD;
use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::g::index_store::IndexStore;
use crate::a::node_id::NodeId;
use crate::b::payload_index::PayloadIndex;
use crate::a::payload_ref::PayloadRef;
use crate::h::pending_meta_index::PendingMetaIndex;
use crate::a::resident_error::ResidentError;
use crate::a::stamp::Stamp;
use crate::c::stamp_observer::StampObserver;
use crate::b::summary_index::SummaryIndex;
use crate::a::lock::lock;
use crate::b::index_error::IndexError::Backend;
use std::iter::Iterator;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::vec::Vec;
use crate::a::save_outcome::SaveOutcome;
use crate::e::check_entry_owner::check_entry_owner;
use crate::a::index_id::IndexId;
impl Index for PendingMetaIndex {
    fn id(&self) -> IndexId {
        self.store.id()
    }
    fn dtype(&self) -> DTypeD {
        self.store.dtype()
    }
    fn access_methods(&self) -> &[AccessMethod] {
        self.store.access_methods()
    }
    fn read(&self, id: EntryId) -> PayloadIndex {
        self.store.read(id)
    }
    fn stamp(&self, id: EntryId) -> Option<Stamp> {
        self.store.stamp(id)
    }
    fn stamps(&self) -> Vec<(EntryId, Stamp)> {
        self.store.stamps()
    }
    fn subscribe(&self) -> StampObserver {
        self.store.subscribe()
    }
    fn delete(&self, id: EntryId) -> Result<Option<Stamp>, IndexError> {
        self.store.delete(id)
    }
    fn save(&self) -> Result<SaveOutcome, IndexError> {
        self.store.save()
    }
    fn summary(&self, node: NodeId) -> Result<SummaryIndex, IndexError> {
        self.store.summary(node)
    }
    fn children(&self, node: NodeId) -> Result<Vec<NodeId>, IndexError> {
        self.store.children(node)
    }
    fn root(&self) -> Result<NodeId, IndexError> {
        self.store.root()
    }
    fn cell_entries(&self, cell: CellId) -> Result<Vec<EntryId>, IndexError> {
        self.store.cell_entries(cell)
    }
    fn byte_ranges(
        &self,
        first: EntryId,
        last: EntryId,
    ) -> Result<Vec<ByteRange>, IndexError> {
        self.store.byte_ranges(first, last)
    }
    fn write(&self, id: EntryId, payload: PayloadRef<'_>) -> Result<Stamp, IndexError> {
        let announced = lock(&self.metas).remove(&id);
        let meta = match &announced {
            Some(meta) => {
                if let Err(error) = check_entry_owner(self.store.as_ref(), id, meta) {
                    lock(&self.metas).insert(id, meta.clone());
                    return Err(Backend(error.to_string()));
                }
                meta.encode()
            }
            None => self.store.read(id).meta.0.to_vec(),
        };
        let outcome = self
            .store
            .write(
                id,
                PayloadRef {
                    vector: payload.vector,
                    meta: &meta,
                },
            );
        if outcome.is_err() {
            if let Some(meta) = announced {
                lock(&self.metas).insert(id, meta);
            }
        }
        outcome
    }
}
