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
use std::fs;
use std::option::Option::Some;

#[test]
fn stale_temp_file_is_overwritten() {
    let dir = TempDirIndex::new("stale");
    fs::write(tmp_of(&dir), vec![0xAB; 100_000]).unwrap();
    let snap = snapshot([1, 2, 3], 1);
    let source = MockSource::with(Some(snap.clone()));
    let saver = saver(&dir, source, 8);
    saver.save().unwrap();
    assert!(! tmp_of(& dir).exists());
    assert_reads_back(saver.path(), &snap);
}
