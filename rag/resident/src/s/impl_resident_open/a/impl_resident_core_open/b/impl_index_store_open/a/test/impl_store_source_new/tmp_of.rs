#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::temp_dir_index::TempDirIndex;
use std::path::PathBuf;

pub(crate) fn tmp_of(dir: &TempDirIndex) -> PathBuf {
    dir.file("index.parquet.tmp")
}
