use crate::f::index_saver::IndexSaver;
#[cfg(test)]
use crate::i::impl_entry_store_upsert::tests::mock_source::MockSource;
use crate::g::impl_index_saver_save::a::save_error::SaveError;
use crate::g::impl_index_saver_save::a::save_outcome::SaveOutcome;
use crate::d::snapshot::Snapshot;
#[cfg(test)]
use crate::i::impl_entry_store_upsert::tests::temp_dir_index::TempDirIndex;
#[cfg(test)]
use crate::i::impl_entry_store_upsert::tests::assert_reads_back::assert_reads_back;
#[cfg(test)]
use crate::i::impl_entry_store_upsert::tests::saver::saver;
#[cfg(test)]
use crate::i::impl_entry_store_upsert::tests::snapshot_fn::snapshot;
#[cfg(test)]
use crate::i::impl_entry_store_upsert::tests::tmp_of::tmp_of;
use std::clone::Clone;
use std::option::Option::Some;
use std::result::Result::Ok;

#[test]
fn writes_snapshot_and_marks_saved_once() {
    let dir = TempDirIndex::new("written");
    let snap = snapshot([2, 5, 9], 7);
    let source = MockSource::with(Some(snap.clone()));
    let saver = saver(&dir, source.clone(), 8);
    assert_eq!(saver.save(), Ok(SaveOutcome::Written { rows : 3, row_groups : 1 }));
    assert_eq!(source.saved(), vec![7]);
    assert!(! tmp_of(& dir).exists());
    assert_reads_back(saver.path(), &snap);
    assert_eq!(saver.save(), Ok(SaveOutcome::Unchanged));
    assert_eq!(source.saved(), vec![7]);
}
