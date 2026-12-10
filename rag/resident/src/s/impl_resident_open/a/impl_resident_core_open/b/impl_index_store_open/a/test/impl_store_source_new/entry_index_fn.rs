use crate::b::entry_data::EntryData;
use crate::a::entry_id::EntryId;
use crate::a::shared_bytes::SharedBytes;
use crate::c::snapshot_entry::SnapshotEntry;
use crate::a::source_ref::SourceRef;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::vector_bytes::vector_bytes;
use std::convert::Into;

pub(crate) fn entryIndex(id: u64, stamp: u64) -> SnapshotEntry {
    SnapshotEntry {
        id: EntryId(id),
        stamp: Stamp(stamp),
        data: EntryData::new(
            vector_bytes(id).into(),
            SourceRef::new(format!("f/{id}.txt"), id * 10, id * 10 + 5),
        ),
    }
}
