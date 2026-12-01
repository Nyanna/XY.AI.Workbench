use crate::a::source_ref::SourceRef;
use crate::b::compute_checksum_parts::compute_checksum_parts::compute_checksum_parts;

pub(crate) fn compute_checksum(vector: &[u8], source: &SourceRef) -> u64 {
    compute_checksum_parts(
        vector,
        &source.target_file,
        source.char_start,
        source.char_end,
    )
}

#[cfg(test)]
#[path = "test/compute_checksum.rs"]
mod tests;
