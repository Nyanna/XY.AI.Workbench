use crate::a::len_bytes::LEN_BYTES;
use crate::b::min_bytes::MIN_BYTES;
use std::vec::Vec;

/// Layout: `name_len u64 | name | char_start u64 | char_end u64 [| ext_len u64 | ext]`, all
/// little-endian. The extension part is omitted when empty; an all-empty meta encodes to no bytes.
pub(crate) fn encode_meta_extended(
    target_file: &str,
    char_start: u64,
    char_end: u64,
    extension: &[u8],
) -> Vec<u8> {
    if target_file.is_empty() && char_start == 0 && char_end == 0 && extension.is_empty() {
        return Vec::new();
    }
    let extension_bytes = if extension.is_empty() { 0 } else { LEN_BYTES + extension.len() };
    let mut out = Vec::with_capacity(MIN_BYTES as usize + target_file.len() + extension_bytes);
    out.extend_from_slice(&(target_file.len() as u64).to_le_bytes());
    out.extend_from_slice(target_file.as_bytes());
    out.extend_from_slice(&char_start.to_le_bytes());
    out.extend_from_slice(&char_end.to_le_bytes());
    if !extension.is_empty() {
        out.extend_from_slice(&(extension.len() as u64).to_le_bytes());
        out.extend_from_slice(extension);
    }
    out
}

#[cfg(test)]
#[path = "test/encode_meta_extended.rs"]
mod tests;
