use crate::d::capability_config::CapabilityConfig;
use crate::c::capability_set::CapabilitySet;
use crate::a::detect_error::DetectError;
use crate::d::detected_capabilities::DetectedCapabilities;
use crate::a::device_handle::DeviceHandle;
use crate::a::name::Name;
use crate::f::detect_capabilities::detect_capabilities::detect_capabilities;
use crate::c::fp16::fp16;
use crate::c::fp32::fp32;
#[cfg(test)]
use crate::j::impl_subengine_core_new::a::impl_capability_set_is_within::tests::has::has;
use crate::c::scoring_fn::scoring;
use std::default::Default;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn given_kernels_can_remove_fp32_on_cpu() {
    let kernels = CapabilitySet::new().with(crate::c::scoring_fn::scoring(), crate::c::fp16::fp16());
    let cfg = CapabilityConfig {
        kernels: Some(kernels),
        ..Default::default()
    };
    let det = detect_capabilities(DeviceHandle::Cpu, None, &cfg).unwrap();
    assert!(! has(& det.capabilities, crate::c::scoring_fn::scoring(), crate::c::fp32::fp32()));
    assert!(det.capabilities.values(& crate::c::scoring_fn::scoring()).is_none());
}
