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
#[cfg(test)]
use crate::i::impl_entry_store_upsert::tests::unavailable_cause::unavailable_cause;
use std::clone::Clone;
use std::io;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;

#[test]
fn directory_sync_failure_keeps_new_file_but_reports_error() {
    let dir = TempDirIndex::new("dirsync");
    let snap = snapshot([1, 2], 4);
    let source = MockSource::with(Some(snap.clone()));
    let saver = saver(&dir, source.clone(), 8);
    let result = saver.save_with(&|_| Err(io::Error::other("sync refused")));
    let cause = unavailable_cause(result, saver.path());
    assert!(cause.contains("directory fsync"), "{cause}");
    assert!(source.saved().is_empty());
    assert!(! tmp_of(& dir).exists());
    assert_reads_back(saver.path(), &snap);
    assert_eq!(saver.save(), Ok(SaveOutcome::Written { rows : 2, row_groups : 1 }));
    assert_eq!(source.saved(), vec![4]);
}
