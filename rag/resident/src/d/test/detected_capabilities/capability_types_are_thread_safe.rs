use crate::d::capability_config::CapabilityConfig;
use crate::a::cpu_features::CpuFeatures;
use crate::a::detect_error::DetectError;
use crate::d::detected_capabilities::DetectedCapabilities;
use std::marker::Send;
use std::marker::Sync;
use std::error::Error;

#[test]
fn capability_types_are_thread_safe() {
    fn check<T: Send + Sync>() {}
    fn check_error<T: Send + Sync + Error>() {}
    check::<CapabilityConfig>();
    check::<CpuFeatures>();
    check::<DetectedCapabilities>();
    check_error::<DetectError>();
}
