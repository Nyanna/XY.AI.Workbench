use crate::d::capability_config::CapabilityConfig;
use crate::c::capability_set::CapabilitySet;
use crate::a::compute_capability::ComputeCapability;
use crate::a::detect_error::DetectError;
use crate::d::detected_capabilities::DetectedCapabilities;
use crate::a::device_handle::DeviceHandle;
use crate::j::impl_subengine_core_new::a::impl_capability_set_is_within::tests::fake_probe::FakeProbe;
use crate::a::name::Name;
use crate::f::detect_capabilities::detect_capabilities::detect_capabilities;
use crate::c::fp32::fp32;
use crate::j::impl_subengine_core_new::a::impl_capability_set_is_within::tests::has::has;
use crate::c::operands::operands;
use crate::c::scoring_fn::scoring;
use crate::c::thread_count::thread_count;
use std::default::Default;
use std::option::Option::None;
use std::option::Option::Some;
use crate::a::device_handle::DeviceHandle::Cpu;

#[test]
fn gpu_probe_is_ignored_for_cpu() {
    let probe = FakeProbe { cc: None, name: None };
    let det = detect_capabilities(
            Cpu,
            Some(&probe),
            &CapabilityConfig::default(),
        )
        .unwrap();
    assert!(has(& det.capabilities, crate::c::operands::operands(), crate::c::fp32::fp32()));
    assert!(has(& det.capabilities, crate::c::scoring_fn::scoring(), crate::c::fp32::fp32()));
    assert!(det.capabilities.values(& crate::c::thread_count::thread_count()).is_some());
}
