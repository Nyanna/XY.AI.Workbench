#[cfg(test)]
use crate::i::impl_entry_store_upsert::tests::temp_dir_index::TempDirIndex;
use std::path::PathBuf;

impl TempDirIndex {
    pub(crate) fn file(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}
