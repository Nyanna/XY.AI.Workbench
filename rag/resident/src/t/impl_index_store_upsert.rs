use crate::a::entry_id::EntryId;
use crate::a::stamp::Stamp;
use crate::t::check_entry_owner::check_entry_owner;
use crate::t::chunk_meta::ChunkMeta;
use crate::t::index_store::IndexStore;
use crate::t::resident_error::ResidentError;
use std::result::Result;

impl IndexStore {
    /// Creates or replaces an entry together with its location. `Index::write` on the store
    /// only refreshes vectors and keeps the stored meta, so locations are set here.
    pub(crate) fn upsert(
        &self,
        id: EntryId,
        vector: &[u8],
        meta: &ChunkMeta,
    ) -> Result<Stamp, ResidentError> {
        check_entry_owner(self.store.as_ref(), id, meta)?;
        self.store
            .upsert(id, vector, &meta.encode())
            .map_err(|e| ResidentError::Index(format!("entry {}: {e}", id.0)))
    }
}

#[cfg(test)]
#[path = "test/impl_index_store_upsert.rs"]
mod tests;
