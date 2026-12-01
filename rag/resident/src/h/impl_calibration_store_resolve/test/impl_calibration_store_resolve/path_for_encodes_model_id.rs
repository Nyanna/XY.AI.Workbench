use crate::e::calibration_store::CalibrationStore;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::temp_dir_calibration::TempDirCalibration;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::store_calibration::storeCalibration;

#[test]
fn path_for_encodes_model_id() {
    let t = TempDirCalibration::new("path");
    let s = storeCalibration(&t);
    let p = s.path_for("cpu", "intfloat/multilingual-e5-small");
    assert_eq!(
        p.file_name().unwrap().to_str().unwrap(),
        "cpu__intfloat%2Fmultilingual-e5-small.calib.txt"
    );
    assert_eq!(p.parent().unwrap(), t.0.as_path());
    let q = s.path_for("gpu", "a b.é_-");
    assert_eq!(
        q.file_name().unwrap().to_str().unwrap(), "gpu__a%20b.%C3%A9_-.calib.txt"
    );
}
