use crate::a::access_method::AccessMethod;
use crate::a::d_type_d::DTypeD;
use crate::a::entry_id::EntryId;
use crate::a::meta_source::MetaSource::Given;
use crate::a::payload_ref::PayloadRef;
use crate::a::save_outcome::SaveOutcome;
use crate::a::stamp::Stamp;
use crate::b::index_error::IndexError;
use crate::b::index_error::IndexError::Backend;
use crate::b::payload_index::PayloadIndex;
use crate::c::stamp_observer::StampObserver;
use crate::d::index::Index;
use crate::g::index_store::IndexStore;
use crate::a::index_id::IndexId;
impl Index for IndexStore {
    fn id(&self) -> IndexId {
        self.id.clone()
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
        let stamp = self.store.delete(id)?;
        if stamp.is_some() {
            self.save_after_change();
        }
        Ok(stamp)
    }
    fn write(&self, id: EntryId, payload: PayloadRef<'_>) -> Result<Stamp, IndexError> {
        if payload.vector.len() != self.store.header.vector_bytes() {
            return Err(
                Backend("vector length does not match the index dimension".into()),
            );
        }
        let stamp = self
            .store
            .upsert_with(id, payload.vector, Given(payload.meta))
            .map_err(|error| Backend(error.to_string()))?;
        self.save_after_change();
        Ok(stamp)
    }
    fn set_lazy_persistence(&self, enabled: bool) -> bool {
        self.persistence.lock().lazy = enabled;
        true
    }
    fn save(&self) -> Result<SaveOutcome, IndexError> {
        IndexStore::save(self).map_err(|e| Backend(e.to_string()))
    }
}
