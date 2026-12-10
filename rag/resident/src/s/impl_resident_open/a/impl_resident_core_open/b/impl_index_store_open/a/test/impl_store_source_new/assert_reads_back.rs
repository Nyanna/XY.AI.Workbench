use crate::b::entry_data::EntryData;
use crate::a::entry_id::EntryId;
use crate::d::lazy_index_file::LazyIndexFile;
use crate::a::open_error::OpenError;
use crate::a::shared_bytes::SharedBytes;
use crate::d::snapshot::Snapshot;
use crate::c::snapshot_entry::SnapshotEntry;
use crate::a::source_ref::SourceRef;
use crate::a::stamp::Stamp;
use crate::d::encode_meta_parts::encode_meta_parts;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::open_index_save::openIndexSave;
use std::iter::Iterator;
use std::ops::Index;
use std::path::Path;

pub(crate) fn assert_reads_back(path: &Path, expected: &Snapshot) {
    let file = openIndexSave(path);
    file.ensure_open().unwrap();
    let stamps = file.stamps().unwrap();
    assert_eq!(stamps.len(), expected.entries.len());
    for (entry, (id, stamp)) in expected.entries.iter().zip(stamps) {
        assert_eq!(id, entry.id);
        assert_eq!(stamp.0, entry.stamp.0);
        assert_eq!(& file.read_vector(id) [..], & entry.data.vector[..]);
        let meta = crate::d::encode_meta_parts::encode_meta_parts(
            &entry.data.source.target_file,
            entry.data.source.char_start,
            entry.data.source.char_end,
        );
        assert_eq!(& file.read_meta(id).unwrap() [..], & meta[..]);
    }
}
