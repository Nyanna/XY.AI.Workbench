use crate::i::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::temp_dir_calibration::TempDirCalibration;
use std::fs::remove_dir_all;
use std::fs::remove_file;
use std::ops::Drop;

impl Drop for TempDirCalibration {
    fn drop(&mut self) {
        let _ = remove_dir_all(&self.0);
        let _ = remove_file(&self.0);
    }
}
