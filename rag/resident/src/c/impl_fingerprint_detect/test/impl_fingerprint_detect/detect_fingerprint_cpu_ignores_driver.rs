use crate::a::cpu_features::CpuFeatures;
#[cfg(test)]
use crate::c::impl_fingerprint_detect::impl_fingerprint_detect::tests::fake_driver::FakeDriver;
use crate::a::fingerprint::Fingerprint;
use crate::c::impl_fingerprint_detect::a::schema_version_calibration::SCHEMA_VERSIONCalibration;
use crate::c::impl_fingerprint_detect::a::cpu_features_text::cpu_features_text;
#[cfg(all(any (target_arch = "x86" , target_arch = "x86_64"), any (target_arch = "x86" , target_arch = "x86_64")))]
use crate::b::detect_cpu_features_capability::detect_cpu_featuresCapability;
use std::convert::Into;
use std::option::Option::Some;

#[test]
fn detect_fingerprint_cpu_ignores_driver() {
    let d = FakeDriver(Some("X".into()), Some((7, 5)), Some("1".into()));
    let fp = Fingerprint::detect("cpu", "m", "e1", Some(&d));
    assert_eq!(fp.schema_version, SCHEMA_VERSIONCalibration);
    assert_eq!((fp.gpu_name.as_str(), fp.compute_capability.as_str()), ("", ""));
    assert_eq!(fp.driver_version, "");
    assert_eq!(fp.cpu_features, cpu_features_text(detect_cpu_featuresCapability()));
    assert_eq!((fp.model_id.as_str(), fp.engine_version.as_str()), ("m", "e1"));
}
