use crate::d::capability_config::CapabilityConfig;
use crate::c::capability_set::CapabilitySet;
use crate::a::detect_error::DetectError;
use crate::d::detected_capabilities::DetectedCapabilities;
use crate::a::device_handle::DeviceHandle;
#[cfg(test)]
use crate::j::impl_subengine_core_new::a::impl_capability_set_is_within::tests::fake_probe::FakeProbe;
use crate::a::name::Name;
use crate::c::batch_size_capability::batch_sizeCapability;
use crate::f::detect_capabilities::detect_capabilities::detect_capabilities;
use crate::c::fp16::fp16;
use crate::c::fp32::fp32;
use crate::c::fusion::fusion;
#[cfg(test)]
use crate::j::impl_subengine_core_new::a::impl_capability_set_is_within::tests::has::has;
use crate::c::int8_dp4a::int8_dp4a;
#[cfg(test)]
use crate::j::impl_subengine_core_new::a::impl_capability_set_is_within::tests::nums::nums;
use crate::c::on_::on;
use crate::c::operands::operands;
#[cfg(test)]
use crate::j::impl_subengine_core_new::a::impl_capability_set_is_within::tests::reference_probe::reference_probe;
use crate::c::scoring_fn::scoring;
use crate::c::tile_size::tile_size;
use std::default::Default;
use std::option::Option::Some;

#[test]
fn given_kernels_replace_catalog_including_numeric_axes() {
    let probe = reference_probe();
    let kernels = CapabilitySet::new()
        .with(crate::c::scoring_fn::scoring(), crate::c::fp32::fp32())
        .with(crate::c::batch_size_capability::batch_sizeCapability(), Name::from_number(8))
        .with(crate::c::tile_size::tile_size(), Name::from_number(64));
    let cfg = CapabilityConfig {
        kernels: Some(kernels),
        ..Default::default()
    };
    let det = detect_capabilities(DeviceHandle::Gpu(0), Some(&probe), &cfg).unwrap();
    let c = &det.capabilities;
    assert_eq!(nums(c, & crate::c::batch_size_capability::batch_sizeCapability()), vec![8]);
    assert_eq!(nums(c, & crate::c::tile_size::tile_size()), vec![64]);
    assert!(has(c, crate::c::scoring_fn::scoring(), crate::c::fp32::fp32()));
    assert!(! has(c, crate::c::scoring_fn::scoring(), crate::c::fp16::fp16()));
    assert!(! has(c, crate::c::scoring_fn::scoring(), crate::c::int8_dp4a::int8_dp4a()));
    assert!(has(c, crate::c::operands::operands(), crate::c::fp16::fp16()));
    assert!(has(c, crate::c::fusion::fusion(), crate::c::on_::on()));
}
