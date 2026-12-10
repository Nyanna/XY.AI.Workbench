use crate::f::index_saver::IndexSaver;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::mock_source::MockSource;
use crate::h::impl_index_store_save::a::save_error::SaveError;
use crate::a::save_outcome::SaveOutcome;
use crate::d::snapshot::Snapshot;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::temp_dir_index::TempDirIndex;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::assert_reads_back::assert_reads_back;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::saver::saver;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::snapshot_fn::snapshot;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::tmp_of::tmp_of;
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
