use crate::a::cpu_features::CpuFeatures;
#[cfg(test)]
use crate::c::impl_fingerprint_detect::impl_fingerprint_detect::tests::fake_driver::FakeDriver;
use crate::a::fingerprint::Fingerprint;
use crate::c::impl_fingerprint_detect::a::cpu_features_text::cpu_features_text;
#[cfg(all(any (target_arch = "x86" , target_arch = "x86_64"), any (target_arch = "x86" , target_arch = "x86_64")))]
use crate::b::detect_cpu_features_capability::detect_cpu_featuresCapability;
use std::convert::Into;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn detect_fingerprint_gpu_uses_driver_and_unknown() {
    let d = FakeDriver(Some("GTX 1660 SUPER".into()), Some((7, 5)), None);
    let fp = Fingerprint::detect("gpu", "m", "e1", Some(&d));
    assert_eq!(fp.gpu_name, "GTX 1660 SUPER");
    assert_eq!(fp.compute_capability, "7.5");
    assert_eq!(fp.driver_version, "unknown");
    let none = Fingerprint::detect("gpu", "m", "e1", None);
    assert_eq!(
        (none.gpu_name.as_str(), none.compute_capability.as_str(), none.driver_version
        .as_str()), ("unknown", "unknown", "unknown")
    );
    assert_eq!(none.cpu_features, cpu_features_text(detect_cpu_featuresCapability()));
}
