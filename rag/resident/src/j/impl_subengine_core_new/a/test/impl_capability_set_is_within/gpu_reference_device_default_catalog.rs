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
use crate::c::off_capability::offCapability;
use crate::c::on_::on;
use crate::c::operands::operands;
#[cfg(test)]
use crate::j::impl_subengine_core_new::a::impl_capability_set_is_within::tests::reference_probe::reference_probe;
use crate::c::scoring_fn::scoring;
#[cfg(test)]
use crate::j::impl_subengine_core_new::a::impl_capability_set_is_within::tests::sorted_capability::sortedCapability;
use crate::c::thread_count::thread_count;
use crate::c::tile_size::tile_size;
use std::default::Default;
use std::iter::Iterator;
use std::option::Option::Some;

#[test]
fn gpu_reference_device_default_catalog() {
    let probe = reference_probe();
    let det = detect_capabilities(
            DeviceHandle::Gpu(0),
            Some(&probe),
            &CapabilityConfig::default(),
        )
        .unwrap();
    let c = &det.capabilities;
    assert_eq!(det.max_seq_len, 512);
    assert!(has(c, crate::c::operands::operands(), crate::c::fp32::fp32()));
    assert!(has(c, crate::c::operands::operands(), crate::c::fp16::fp16()));
    assert!(has(c, crate::c::scoring_fn::scoring(), crate::c::int8_dp4a::int8_dp4a()));
    assert!(has(c, crate::c::fusion::fusion(), crate::c::on_::on()));
    assert!(has(c, crate::c::fusion::fusion(), crate::c::off_capability::offCapability()));
    assert_eq!(sortedCapability(nums(c, & crate::c::batch_size_capability::batch_sizeCapability())), vec![1, 8, 32]);
    assert_eq!(sortedCapability(nums(c, & crate::c::tile_size::tile_size())), vec![16, 32, 64, 128, 256, 512]);
    assert!(c.values(& crate::c::thread_count::thread_count()).is_none());
    assert_eq!(c.axes().count(), 6);
    assert_eq!(c.iter().count(), 18);
    assert!(
        c.iter().all(| (_, v) | ! v.as_str().to_ascii_lowercase().contains("tensor"))
    );
}
