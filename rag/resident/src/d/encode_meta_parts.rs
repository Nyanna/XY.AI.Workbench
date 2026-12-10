use crate::c::encode_meta_extended::encode_meta_extended;
use std::vec::Vec;

pub(crate) fn encode_meta_parts(
    target_file: &str,
    char_start: u64,
    char_end: u64,
) -> Vec<u8> {
    encode_meta_extended(target_file, char_start, char_end, &[])
}

#[cfg(test)]
#[path = "test/encode_meta_parts.rs"]
mod tests;
