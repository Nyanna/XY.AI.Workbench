use crate::a::resident_error::ResidentError::Index;
use crate::a::chunk_meta::ChunkMeta;
use crate::b::entry_error::EntryError;
use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::g::index_store::IndexStore;
use crate::a::resident_error::ResidentError;
use crate::a::stamp::Stamp;
use crate::e::check_entry_owner::check_entry_owner;
use std::convert::AsRef;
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
            .map_err(|e| Index(format!("entry {}: {e}", id.0)))
    }
}
