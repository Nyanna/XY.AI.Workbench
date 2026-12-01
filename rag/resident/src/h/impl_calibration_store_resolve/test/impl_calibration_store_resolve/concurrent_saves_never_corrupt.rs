use crate::e::calibration_record::CalibrationRecord;
use crate::e::calibration_store::CalibrationStore;
use crate::d::impl_model_descriptor_e5_small_repo_default::a::impl_model_descriptor_e5_small_default::a::e5_small_model_id::E5_SMALL_MODEL_ID;
use crate::b::persist_error::PersistError;
use crate::c::precision_profile::PrecisionProfile;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::temp_dir_calibration::TempDirCalibration;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::leftover_tmp_files::leftover_tmp_files;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::record_calibration::recordCalibration;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::store_calibration::storeCalibration;
use std::clone::Clone;
use std::result::Result::Ok;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::vec::Vec;

#[test]
fn concurrent_saves_never_corrupt() {
    let t = TempDirCalibration::new("concurrent");
    let s = Arc::new(storeCalibration(&t));
    let readers_ok = Arc::new(std::sync::atomic::AtomicBool::new(true));
    let mut handles = Vec::new();
    for i in 0..6 {
        let s = Arc::clone(&s);
        let ok = Arc::clone(&readers_ok);
        handles
            .push(
                std::thread::spawn(move || {
                    for j in 0..15 {
                        let r = recordCalibration(&format!("{i}-{j}"));
                        s.save(&r).unwrap();
                        match s.load("cpu", E5_SMALL_MODEL_ID) {
                            Ok(l) if l.profiles.len() == 2 => {}
                            _ => ok.store(false, Ordering::Relaxed),
                        }
                    }
                }),
            );
    }
    for h in handles {
        h.join().unwrap();
    }
    assert!(readers_ok.load(Ordering::Relaxed));
    assert_eq!(leftover_tmp_files(& t.0), 0);
}
