use crate::c::encode_meta_extended::encode_meta_extended;
use crate::t::chunk_meta::ChunkMeta;
use crate::t::chunk_meta_version::CHUNK_META_VERSION;
use std::vec::Vec;
impl ChunkMeta {
    /// `path` and the byte range form the source reference of the index meta; the other fields
    /// travel in its extension, little-endian:
    /// `version u8 | root_len u64 | root | line_start u32 | line_end u32 | chunk u32 |
    /// file_len u64 | mtime_secs i64 | mtime_nanos u32 (version 2 only)`.
    pub(crate) fn encode(&self) -> Vec<u8> {
        let mut extension = Vec::with_capacity(41 + self.root.len());
        extension
            .push(
                if self.mtime_nanos.is_some() {
                    CHUNK_META_VERSION_NANOS
                } else {
                    CHUNK_META_VERSION
                },
            );
        extension.extend_from_slice(&(self.root.len() as u64).to_le_bytes());
        extension.extend_from_slice(self.root.as_bytes());
        extension.extend_from_slice(&self.line_start.to_le_bytes());
        extension.extend_from_slice(&self.line_end.to_le_bytes());
        extension.extend_from_slice(&self.chunk.to_le_bytes());
        extension.extend_from_slice(&self.file_len.to_le_bytes());
        extension.extend_from_slice(&self.mtime_secs.to_le_bytes());
        if let Some(nanos) = self.mtime_nanos {
            extension.extend_from_slice(&nanos.to_le_bytes());
        }
        encode_meta_extended(&self.path, self.byte_start, self.byte_end, &extension)
    }
}
#[cfg(test)]
#[path = "test/impl_chunk_meta_encode.rs"]
mod tests;
use crate::t::chunk_meta_version::CHUNK_META_VERSION_NANOS;
