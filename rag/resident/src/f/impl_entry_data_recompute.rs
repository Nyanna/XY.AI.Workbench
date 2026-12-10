use crate::b::entry_data::EntryData;
use crate::a::shared_bytes::SharedBytes;
use crate::a::source_ref::SourceRef;
use crate::e::compute_checksum::compute_checksum;

impl EntryData {
    pub(crate) fn recompute(&mut self) -> u64 {
        self.checksum = compute_checksum(&self.vector, &self.source);
        self.checksum
    }
}
