use crate::a::chunk_meta::ChunkMeta;
use crate::a::entry_id::EntryId;
use crate::d::index::Index;
use crate::a::meta_error::MetaError;
use crate::b::payload_index::PayloadIndex;
use crate::a::resident_error::ResidentError;
use crate::a::shared_bytes::SharedBytes;
use crate::a::resident_error::ResidentError::Index as ResidentErrorIndex;
use std::cmp::PartialEq;
use std::result::Result::Err;
use std::result::Result::Ok;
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
        ResidentErrorIndex(format!("entry {}: stored meta is unreadable: {e}", id.0))
    })?;
    if stored.path != meta.path || stored.chunk != meta.chunk {
        return Err(ResidentErrorIndex(format!(
            "entry id {} collision: stored {}#{}, new {}#{}",
            id.0, stored.path, stored.chunk, meta.path, meta.chunk
        )));
    }
    Ok(())
}
