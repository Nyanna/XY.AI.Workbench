use crate::d::capability_config::CapabilityConfig;
use crate::c::capability_set::CapabilitySet;
use crate::a::detect_error::DetectError;
use crate::d::detected_capabilities::DetectedCapabilities;
use crate::a::name::Name;
use crate::f::detect_capabilities::detect_capabilities::detect_capabilities;
use crate::c::fp16::fp16;
use crate::c::fp32_fn::fp32;
use crate::j::impl_subengine_core_new::a::impl_capability_set_is_within::tests::has::has;
use crate::c::scoring_fn::scoring;
use crate::a::device_handle::DeviceHandle::Cpu;
use std::default::Default;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn given_kernels_can_remove_fp32_on_cpu() {
    let kernels = CapabilitySet::new().with(scoring(), fp16());
    let cfg = CapabilityConfig {
        kernels: Some(kernels),
        ..Default::default()
    };
    let det = detect_capabilities(Cpu, None, &cfg).unwrap();
    assert!(! has(& det.capabilities, scoring(), crate::c::fp32_fn::fp32()));
    assert!(det.capabilities.values(& scoring()).is_none());
}
