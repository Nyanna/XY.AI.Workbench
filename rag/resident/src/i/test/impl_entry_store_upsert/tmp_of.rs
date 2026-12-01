#[cfg(test)]
use crate::i::impl_entry_store_upsert::tests::temp_dir_index::TempDirIndex;
use std::path::PathBuf;

pub(crate) fn tmp_of(dir: &TempDirIndex) -> PathBuf {
    dir.file("index.parquet.tmp")
}
