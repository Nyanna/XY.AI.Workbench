#[cfg(test)]
use crate::i::impl_entry_store_upsert::tests::temp_dir_index::TempDirIndex;
use std::fs;
use std::ops::Drop;

impl Drop for TempDirIndex {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
