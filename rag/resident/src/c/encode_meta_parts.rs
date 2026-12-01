use crate::b::min_bytes::MIN_BYTES;
use std::vec::Vec;

pub(crate) fn encode_meta_parts(target_file: &str, char_start: u64, char_end: u64) -> Vec<u8> {
    if target_file.is_empty() && char_start == 0 && char_end == 0 {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(MIN_BYTES as usize + target_file.len());
    out.extend_from_slice(&(target_file.len() as u64).to_le_bytes());
    out.extend_from_slice(target_file.as_bytes());
    out.extend_from_slice(&char_start.to_le_bytes());
    out.extend_from_slice(&char_end.to_le_bytes());
    out
}

#[cfg(test)]
#[path = "test/encode_meta_parts.rs"]
mod tests;
