use crate::a::checksum_mismatch::ChecksumMismatch;
use crate::a::source_ref::SourceRef;
use crate::e::compute_checksum::compute_checksum;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

pub(crate) fn verify_checksum(
    vector: &[u8],
    source: &SourceRef,
    stored: u64,
) -> Result<(), ChecksumMismatch> {
    let computed = compute_checksum(vector, source);
    if computed == stored {
        Ok(())
    } else {
        Err(ChecksumMismatch {
            stored,
            computed,
        })
    }
}
