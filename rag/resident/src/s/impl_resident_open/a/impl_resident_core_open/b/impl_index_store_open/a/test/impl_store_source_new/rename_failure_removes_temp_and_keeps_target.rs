use crate::f::index_saver::IndexSaver;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::mock_source::MockSource;
use crate::h::impl_index_store_save::a::save_error::SaveError;
use crate::a::save_outcome::SaveOutcome;
use crate::d::snapshot::Snapshot;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::temp_dir_index::TempDirIndex;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::saver::saver;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::snapshot_fn::snapshot;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::tmp_of::tmp_of;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::unavailable_cause::unavailable_cause;
use std::clone::Clone;
use std::fs;
use std::option::Option::Some;
use std::fs::create_dir;
use std::fs::write;

#[test]
fn rename_failure_removes_temp_and_keeps_target() {
    let dir = TempDirIndex::new("rename");
    let target = dir.file("index.parquet");
    create_dir(&target).unwrap();
    write(target.join("keep"), b"x").unwrap();
    let source = MockSource::with(Some(snapshot([1], 1)));
    let saver = saver(&dir, source.clone(), 8);
    let cause = unavailable_cause(saver.save(), saver.path());
    assert!(cause.contains("rename"), "{cause}");
    assert!(! tmp_of(& dir).exists());
    assert!(target.join("keep").exists());
    assert!(source.saved().is_empty());
}
