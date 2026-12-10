use crate::b::entry_data::EntryData;
use crate::a::shared_bytes::SharedBytes;
use crate::a::source_ref::SourceRef;
use crate::e::compute_checksum::compute_checksum;

impl EntryData {
    pub(crate) fn new(vector: SharedBytes, source: SourceRef) -> EntryData {
        let checksum = compute_checksum(&vector, &source);
        EntryData {
            vector,
            source,
            checksum,
        }
    }
}
