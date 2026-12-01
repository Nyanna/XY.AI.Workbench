use crate::b::entry_data::EntryData;
use crate::a::shared_bytes::SharedBytes;
use crate::a::source_ref::SourceRef;

impl EntryData {
    pub(crate) fn from_stored(
        vector: SharedBytes,
        source: SourceRef,
        stored_checksum: u64,
    ) -> EntryData {
        EntryData {
            vector,
            source,
            checksum: stored_checksum,
        }
    }
}
