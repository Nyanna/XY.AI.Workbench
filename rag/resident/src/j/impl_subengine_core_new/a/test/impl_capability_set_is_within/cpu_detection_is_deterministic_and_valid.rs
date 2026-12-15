use crate::d::capability_config::CapabilityConfig;
use crate::c::capability_set::CapabilitySet;
use crate::a::detect_error::DetectError;
use crate::d::detected_capabilities::DetectedCapabilities;
use crate::a::device_handle::DeviceHandle;
use crate::a::name::Name;
use crate::f::detect_capabilities::detect_capabilities::detect_capabilities;
use crate::c::fp32::fp32;
use crate::j::impl_subengine_core_new::a::impl_capability_set_is_within::tests::has::has;
use crate::c::scoring_fn::scoring;
use std::default::Default;
use std::option::Option::None;
use crate::a::device_handle::DeviceHandle::CpuHandle;

#[test]
fn cpu_detection_is_deterministic_and_valid() {
    let cfg = CapabilityConfig::default();
    let a = detect_capabilities(CpuHandle, None, &cfg).unwrap();
    let b = detect_capabilities(CpuHandle, None, &cfg).unwrap();
    assert_eq!(a, b);
    for axis in a.capabilities.axes() {
        assert!(! a.capabilities.values(axis).unwrap().is_empty());
    }
    assert!(has(& a.capabilities, crate::c::scoring_fn::scoring(), crate::c::fp32::fp32()));
}
