use crate::b::entry_data::EntryData;
use crate::a::entry_id::EntryId;
use crate::f::index_saver::IndexSaver;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::mock_source::MockSource;
use crate::h::impl_index_store_save::a::save_error::SaveError;
use crate::a::save_outcome::SaveOutcome;
use crate::a::shared_bytes::SharedBytes;
use crate::d::snapshot::Snapshot;
use crate::c::snapshot_entry::SnapshotEntry;
use crate::a::source_ref::SourceRef;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::temp_dir_index::TempDirIndex;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::saver::saver;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::snapshot_fn::snapshot;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::tmp_of::tmp_of;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::unavailable_cause::unavailable_cause;
use std::clone::Clone;
use std::convert::Into;
use std::fs;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::ops::IndexMut;
use std::option::Option::Some;

#[test]
fn invalid_snapshots_leave_target_untouched() {
    let mut wrong_length = snapshot([1, 2], 1);
    wrong_length.entries[1].data = EntryData::new(
        vec![0u8; 3].into(),
        SourceRef::new("f", 0, 1),
    );
    let mut unsorted = snapshot([1, 2], 2);
    unsorted.entries.swap(0, 1);
    let mut duplicate = snapshot([1, 2], 3);
    duplicate.entries[1].id = EntryId(1);
    let mut stamp_zero = snapshot([1, 2], 4);
    stamp_zero.entries[0].stamp = Stamp(0);
    let mut stamp_above_max = snapshot([1, 2], 5);
    stamp_above_max.max_stamp = 1;
    for (i, snap) in [wrong_length, unsorted, duplicate, stamp_zero, stamp_above_max]
        .into_iter()
        .enumerate()
    {
        let dir = TempDirIndex::new(&format!("invalid_{i}"));
        fs::write(dir.file("index.parquet"), b"OLD").unwrap();
        let source = MockSource::with(Some(snap));
        let saver = saver(&dir, source.clone(), 8);
        let cause = unavailable_cause(saver.save(), saver.path());
        assert!(! cause.is_empty());
        assert_eq!(fs::read(saver.path()).unwrap(), b"OLD");
        assert!(! tmp_of(& dir).exists());
        assert!(source.saved().is_empty());
    }
}
