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
use std::clone::Clone;
use std::default::Default;
use std::option::Option::Some;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::result::Result::Ok;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;

#[test]
fn poisoned_lock_is_reused() {
    let dir = TempDirIndex::new("poison");
    let source = Arc::new(MockSource {
        current: Mutex::new(Some(snapshot([1], 1))),
        panic_once: AtomicBool::new(true),
        ..MockSource::default()
    });
    let saver = saver(&dir, source.clone(), 8);
    assert!(catch_unwind(AssertUnwindSafe(|| saver.save())).is_err());
    assert_eq!(saver.save(), Ok(SaveOutcome::Written { rows : 1, row_groups : 1 }));
}
