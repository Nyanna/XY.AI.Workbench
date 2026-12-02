use crate::a::entry_id::EntryId;
use crate::d::index::Index;
use crate::t::chunk_meta::ChunkMeta;
use crate::t::resident_error::ResidentError;
use std::result::Result;

/// Rejects writing `meta` over an existing entry of another path or chunk, which can only
/// happen on an entry id collision.
pub(crate) fn check_entry_owner(
    index: &dyn Index,
    id: EntryId,
    meta: &ChunkMeta,
) -> Result<(), ResidentError> {
    let existing = index.read(id);
    if existing.vector.is_empty() && existing.meta.is_empty() {
        return Ok(());
    }
    let stored = ChunkMeta::decode(&existing.meta).map_err(|e| {
        ResidentError::Index(format!("entry {}: stored meta is unreadable: {e}", id.0))
    })?;
    if stored.path != meta.path || stored.chunk != meta.chunk {
        return Err(ResidentError::Index(format!(
            "entry id {} collision: stored {}#{}, new {}#{}",
            id.0, stored.path, stored.chunk, meta.path, meta.chunk
        )));
    }
    Ok(())
}

#[cfg(test)]
#[path = "test/check_entry_owner.rs"]
mod tests;
