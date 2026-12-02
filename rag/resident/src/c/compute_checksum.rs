use crate::a::source_ref::SourceRef;
use crate::b::compute_checksum_parts::compute_checksum_parts::compute_checksum_parts;
pub(crate) fn compute_checksum(vector: &[u8], source: &SourceRef) -> u64 {
    extend_checksum(
        compute_checksum_parts(
            vector,
            &source.target_file,
            source.char_start,
            source.char_end,
        ),
        &source.extension,
    )
}
#[cfg(test)]
#[path = "test/compute_checksum.rs"]
mod tests;
use crate::b::extend_checksum::extend_checksum;
