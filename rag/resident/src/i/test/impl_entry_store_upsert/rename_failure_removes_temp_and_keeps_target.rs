use crate::f::index_saver::IndexSaver;
#[cfg(test)]
use crate::i::impl_entry_store_upsert::tests::mock_source::MockSource;
use crate::g::impl_index_saver_save::a::save_error::SaveError;
use crate::g::impl_index_saver_save::a::save_outcome::SaveOutcome;
use crate::d::snapshot::Snapshot;
#[cfg(test)]
use crate::i::impl_entry_store_upsert::tests::temp_dir_index::TempDirIndex;
#[cfg(test)]
use crate::i::impl_entry_store_upsert::tests::saver::saver;
#[cfg(test)]
use crate::i::impl_entry_store_upsert::tests::snapshot_fn::snapshot;
#[cfg(test)]
use crate::i::impl_entry_store_upsert::tests::tmp_of::tmp_of;
#[cfg(test)]
use crate::i::impl_entry_store_upsert::tests::unavailable_cause::unavailable_cause;
use std::clone::Clone;
use std::fs;
use std::option::Option::Some;

#[test]
fn rename_failure_removes_temp_and_keeps_target() {
    let dir = TempDirIndex::new("rename");
    let target = dir.file("index.parquet");
    fs::create_dir(&target).unwrap();
    fs::write(target.join("keep"), b"x").unwrap();
    let source = MockSource::with(Some(snapshot([1], 1)));
    let saver = saver(&dir, source.clone(), 8);
    let cause = unavailable_cause(saver.save(), saver.path());
    assert!(cause.contains("rename"), "{cause}");
    assert!(! tmp_of(& dir).exists());
    assert!(target.join("keep").exists());
    assert!(source.saved().is_empty());
}
