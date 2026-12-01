use crate::b::index_header::IndexHeader;
use crate::f::index_saver::IndexSaver;
#[cfg(test)]
use crate::i::impl_entry_store_upsert::tests::mock_source::MockSource;
use crate::c::save_config::SaveConfig;
#[cfg(test)]
use crate::i::impl_entry_store_upsert::tests::temp_dir_index::TempDirIndex;
#[cfg(test)]
use crate::i::impl_entry_store_upsert::tests::header_index_save::headerIndexSave;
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
