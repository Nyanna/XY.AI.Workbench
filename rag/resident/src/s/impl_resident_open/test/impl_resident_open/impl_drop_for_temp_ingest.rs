use std::fs::remove_dir_all;
use crate::s::impl_resident_open::impl_resident_open::tests::temp_ingest::TempIngest;
use std::ops::Drop;

impl Drop for TempIngest {
    fn drop(&mut self) {
        let _ = remove_dir_all(&self.0);
    }
}
