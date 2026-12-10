#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::temp_dir_index::TempDirIndex;
use std::path::PathBuf;

impl TempDirIndex {
    pub(crate) fn file(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}
