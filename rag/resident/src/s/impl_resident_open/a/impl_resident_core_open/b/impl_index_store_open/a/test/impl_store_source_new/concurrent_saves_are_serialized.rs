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
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::option::Option::Some;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::Ordering;
use std::time::Duration;
use std::vec::Vec;

#[test]
fn concurrent_saves_are_serialized() {
    let dir = TempDirIndex::new("concurrent");
    let source = Arc::new(MockSource {
        current: Mutex::new(Some(snapshot([1, 2, 3], 9))),
        delay: Duration::from_millis(30),
        ..MockSource::default()
    });
    let saver = Arc::new(saver(&dir, source.clone(), 8));
    let handles: Vec<_> = (0..4)
        .map(|_| {
            let saver = saver.clone();
            std::thread::spawn(move || saver.save().unwrap())
        })
        .collect();
    let outcomes: Vec<SaveOutcome> = handles
        .into_iter()
        .map(|h| h.join().unwrap())
        .collect();
    let written = outcomes
        .iter()
        .filter(|o| matches!(o, SaveOutcome::Written { .. }))
        .count();
    assert_eq!(written, 1);
    assert_eq!(source.max_active.load(Ordering::SeqCst), 1);
    assert_eq!(source.taken.load(Ordering::SeqCst), 4);
    assert_eq!(source.saved(), vec![9]);
}
