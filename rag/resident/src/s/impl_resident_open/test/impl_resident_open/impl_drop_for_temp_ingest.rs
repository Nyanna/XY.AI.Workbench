use crate::s::impl_resident_open::impl_resident_open::tests::temp_ingest::TempIngest;
use std::fs;
use std::ops::Drop;
use std::fs::remove_dir_all;

impl Drop for TempIngest {
    fn drop(&mut self) {
        let _ = remove_dir_all(&self.0);
    }
}
