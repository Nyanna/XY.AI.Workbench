use crate::b::index_header::IndexHeader;
use crate::f::index_saver::IndexSaver;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::mock_source::MockSource;
use crate::c::save_config::SaveConfig;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::temp_dir_index::TempDirIndex;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::header_index_save::headerIndexSave;
use std::sync::Arc;

pub(crate) fn saver(dir: &TempDirIndex, source: Arc<MockSource>, row_group_rows: usize) -> IndexSaver {
    IndexSaver::new(
        SaveConfig {
            path: dir.file("index.parquet"),
            header: headerIndexSave(),
            row_group_rows,
        },
        source,
    )
}
