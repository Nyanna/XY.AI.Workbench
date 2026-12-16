use crate::a::cpu_features::CpuFeatures;
use crate::c::impl_fingerprint_detect::a::driver_info::DriverInfo;
use crate::a::fingerprint::Fingerprint;
use crate::c::impl_fingerprint_detect::a::schema_version_calibration::SCHEMA_VERSIONCalibration;
use crate::c::impl_fingerprint_detect::a::cpu_features_text::cpu_features_text;
#[cfg(any (target_arch = "x86" , target_arch = "x86_64"))]
use crate::b::detect_cpu_features_capability::detect_cpu_featuresCapability;
use std::cmp::PartialEq;
use std::default::Default;
use std::option::Option;
use std::string::String;
use std::string::ToString;

impl Fingerprint {
    pub(crate) fn detect(
        subengine: &str,
        model_id: &str,
        engine_version: &str,
        driver: Option<&dyn DriverInfo>,
    ) -> Fingerprint {
        let (gpu_name, compute_capability, driver_version) = if subengine == "gpu" {
            (
                driver.and_then(|d| d.gpu_name()).unwrap_or_else(|| UNKNOWN.to_string()),
                driver
                    .and_then(|d| d.compute_capability())
                    .map(|(major, minor)| format!("{major}.{minor}"))
                    .unwrap_or_else(|| UNKNOWN.to_string()),
                driver
                    .and_then(|d| d.driver_version())
                    .unwrap_or_else(|| UNKNOWN.to_string()),
            )
        } else {
            (String::new(), String::new(), String::new())
        };
        Fingerprint {
            schema_version: SCHEMA_VERSIONCalibration,
            subengine: subengine.to_string(),
            gpu_name,
            compute_capability,
            driver_version,
            cpu_features: cpu_features_text(detect_cpu_featuresCapability()),
            model_id: model_id.to_string(),
            engine_version: engine_version.to_string(),
            ..Fingerprint::default()
        }
    }
}

pub(crate) const UNKNOWN: &str = "unknown";

#[cfg(test)]
#[path = "test/impl_fingerprint_detect.rs"]
mod tests;
