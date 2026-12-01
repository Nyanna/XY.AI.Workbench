use crate::a::checksum_mismatch::ChecksumMismatch;
use crate::b::entry_data::EntryData;
use crate::a::shared_bytes::SharedBytes;
use crate::a::source_ref::SourceRef;
use crate::d::impl_entry_data_verify::a::verify_checksum::verify_checksum;
use std::result::Result;

impl EntryData {
    pub(crate) fn verify(&self) -> Result<(), ChecksumMismatch> {
        verify_checksum(&self.vector, &self.source, self.checksum)
    }
}

#[cfg(test)]
#[path = "test/impl_entry_data_verify.rs"]
mod tests;
