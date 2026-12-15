use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::temp_dir_index::TempDirIndex;
use std::fs;
use std::ops::Drop;
use std::fs::remove_dir_all;

impl Drop for TempDirIndex {
    fn drop(&mut self) {
        let _ = remove_dir_all(&self.0);
    }
}
