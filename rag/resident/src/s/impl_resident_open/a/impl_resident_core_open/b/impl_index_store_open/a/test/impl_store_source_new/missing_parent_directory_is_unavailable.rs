use crate::b::index_header::IndexHeader;
use crate::f::index_saver::IndexSaver;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::mock_source::MockSource;
use crate::c::save_config::SaveConfig;
use crate::h::impl_index_store_save::a::save_error::SaveError;
use crate::a::save_outcome::SaveOutcome;
use crate::d::snapshot::Snapshot;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::temp_dir_index::TempDirIndex;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::header_index_save::headerIndexSave;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::snapshot_fn::snapshot;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::unavailable_cause::unavailable_cause;
use std::clone::Clone;
use std::option::Option::Some;

#[test]
fn missing_parent_directory_is_unavailable() {
    let dir = TempDirIndex::new("no_parent");
    let source = MockSource::with(Some(snapshot([1], 1)));
    let saver = IndexSaver::new(
        SaveConfig {
            path: dir.file("missing/index.parquet"),
            header: headerIndexSave(),
            row_group_rows: 8,
        },
        source.clone(),
    );
    unavailable_cause(saver.save(), saver.path());
    assert!(source.saved().is_empty());
}
