use crate::f::index_saver::IndexSaver;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::mock_source::MockSource;
use crate::h::impl_index_store_save::a::save_error::SaveError;
use crate::a::save_outcome::SaveOutcome;
use crate::d::snapshot::Snapshot;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::temp_dir_index::TempDirIndex;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::saver::saver;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::snapshot_fn::snapshot;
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
