use crate::d::capability_config::CapabilityConfig;
use crate::c::capability_set::CapabilitySet;
use crate::a::detect_error::DetectError;
use crate::d::detected_capabilities::DetectedCapabilities;
use crate::a::device_handle::DeviceHandle;
use crate::j::impl_subengine_core_new::a::impl_capability_set_is_within::tests::fake_probe::FakeProbe;
use crate::a::name::Name;
use crate::c::batch_size_capability::batch_sizeCapability;
use crate::f::detect_capabilities::detect_capabilities::detect_capabilities;
use crate::c::fp32::fp32;
use crate::j::impl_subengine_core_new::a::impl_capability_set_is_within::tests::has::has;
use crate::j::impl_subengine_core_new::a::impl_capability_set_is_within::tests::reference_probe::reference_probe;
use crate::c::scoring_fn::scoring;
use crate::c::tile_size::tile_size;
use std::option::Option::None;
use std::option::Option::Some;
use crate::a::device_handle::DeviceHandle::GpuHandle;

#[test]
fn empty_numeric_axes_are_not_created() {
    let probe = reference_probe();
    let cfg = CapabilityConfig {
        batch_sizes: Some(vec![]),
        tile_sizes: Some(vec![1000]),
        max_seq_len: Some(64),
        kernels: None,
    };
    let det = detect_capabilities(GpuHandle(0), Some(&probe), &cfg).unwrap();
    assert!(det.capabilities.values(& crate::c::batch_size_capability::batch_sizeCapability()).is_none());
    assert!(det.capabilities.values(& crate::c::tile_size::tile_size()).is_none());
    assert!(has(& det.capabilities, crate::c::scoring_fn::scoring(), crate::c::fp32::fp32()));
}
