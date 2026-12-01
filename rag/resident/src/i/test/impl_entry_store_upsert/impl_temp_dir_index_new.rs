#[cfg(test)]
use crate::i::impl_entry_store_upsert::tests::temp_dir_index::TempDirIndex;
use std::fs;

impl TempDirIndex {
    pub(crate) fn new(name: &str) -> TempDirIndex {
        let dir = std::env::temp_dir()
            .join(format!("index_save_{}_{}", std::process::id(), name));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        TempDirIndex(dir)
    }
}
