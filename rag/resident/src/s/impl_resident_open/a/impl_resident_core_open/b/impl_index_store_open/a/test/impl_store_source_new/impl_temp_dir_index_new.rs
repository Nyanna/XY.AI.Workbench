use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::temp_dir_index::TempDirIndex;
use std::fs;
use std::env::temp_dir;
use std::fs::create_dir_all;
use std::fs::remove_dir_all;

impl TempDirIndex {
    pub(crate) fn new(name: &str) -> TempDirIndex {
        let dir = temp_dir()
            .join(format!("index_save_{}_{}", std::process::id(), name));
        let _ = remove_dir_all(&dir);
        create_dir_all(&dir).unwrap();
        TempDirIndex(dir)
    }
}
