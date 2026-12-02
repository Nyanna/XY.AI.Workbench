use crate::a::entry_id::EntryId;
use crate::b::compute_checksum_parts::a::fnv1a64::Fnv1a64;

/// Stable entry id: FNV-1a 64 over
/// `index_len u64 | index | path_len u64 | path | chunk u32`, little-endian. Changing this
/// layout orphans every entry of existing indexes.
pub(crate) fn entry_id_for(index: &str, rel_path: &str, chunk: u32) -> EntryId {
    let mut hash = Fnv1a64::new();
    hash.write_u64(index.len() as u64);
    hash.write(index.as_bytes());
    hash.write_u64(rel_path.len() as u64);
    hash.write(rel_path.as_bytes());
    hash.write(&chunk.to_le_bytes());
    EntryId(hash.0)
}

#[cfg(test)]
#[path = "test/entry_id_for.rs"]
mod tests;
