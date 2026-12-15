use crate::e::calibration_record::CalibrationRecord;
use crate::e::calibration_store::CalibrationStore;
use crate::d::impl_model_descriptor_e5_small_default::a::e5_small_model_id::E5_SMALL_MODEL_ID;
use crate::b::persist_error::PersistError;
use crate::c::precision_profile::PrecisionProfile;
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::temp_dir_calibration::TempDirCalibration;
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::leftover_tmp_files::leftover_tmp_files;
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::record_calibration::recordCalibration;
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::store_calibration::storeCalibration;
use std::clone::Clone;
use std::result::Result::Ok;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::vec::Vec;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering::Relaxed;
use std::thread::spawn;

#[test]
fn concurrent_saves_never_corrupt() {
    let t = TempDirCalibration::new("concurrent");
    let s = Arc::new(storeCalibration(&t));
    let readers_ok = Arc::new(AtomicBool::new(true));
    let mut handles = Vec::new();
    for i in 0..6 {
        let s = Arc::clone(&s);
        let ok = Arc::clone(&readers_ok);
        handles
            .push(
                spawn(move || {
                    for j in 0..15 {
                        let r = recordCalibration(&format!("{i}-{j}"));
                        s.save(&r).unwrap();
                        match s.load("cpu", E5_SMALL_MODEL_ID) {
                            Ok(l) if l.profiles.len() == 2 => {}
                            _ => ok.store(false, Relaxed),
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
