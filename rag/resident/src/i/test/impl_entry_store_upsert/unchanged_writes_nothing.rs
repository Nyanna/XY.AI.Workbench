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
use crate::i::impl_entry_store_upsert::tests::tmp_of::tmp_of;
use std::clone::Clone;
use std::option::Option::None;
use std::result::Result::Ok;

#[test]
fn unchanged_writes_nothing() {
    let dir = TempDirIndex::new("unchanged");
    let source = MockSource::with(None);
    let saver = saver(&dir, source.clone(), 8);
    assert_eq!(saver.save(), Ok(SaveOutcome::Unchanged));
    assert!(! saver.path().exists());
    assert!(! tmp_of(& dir).exists());
    assert!(source.saved().is_empty());
}
