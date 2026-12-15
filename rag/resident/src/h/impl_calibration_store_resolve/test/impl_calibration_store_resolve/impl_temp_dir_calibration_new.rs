use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::temp_dir_calibration::TempDirCalibration;
use std::fs;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use std::env::temp_dir;
use std::fs::remove_dir_all;

impl TempDirCalibration {
    pub(crate) fn new(tag: &str) -> TempDirCalibration {
        static N: AtomicU64 = AtomicU64::new(0);
        let p = temp_dir()
            .join(
                format!(
                    "calib_store_{tag}_{}_{}", std::process::id(), N.fetch_add(1,
                    Ordering::Relaxed)
                ),
            );
        let _ = remove_dir_all(&p);
        TempDirCalibration(p)
    }
}
