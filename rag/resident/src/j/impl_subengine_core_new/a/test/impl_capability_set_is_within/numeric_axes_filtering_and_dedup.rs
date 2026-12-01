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
#[cfg(test)]
use crate::j::impl_subengine_core_new::a::impl_capability_set_is_within::tests::nums::nums;
#[cfg(test)]
use crate::j::impl_subengine_core_new::a::impl_capability_set_is_within::tests::reference_probe::reference_probe;
#[cfg(test)]
use crate::j::impl_subengine_core_new::a::impl_capability_set_is_within::tests::sorted_capability::sortedCapability;
use crate::c::tile_size::tile_size;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn numeric_axes_filtering_and_dedup() {
    let probe = reference_probe();
    let cfg = CapabilityConfig {
        batch_sizes: Some(vec![0, 4, 4, 2]),
        tile_sizes: Some(vec![0, 24, 100, 100, 200, 300]),
        max_seq_len: Some(200),
        kernels: None,
    };
    let det = detect_capabilities(DeviceHandle::Gpu(0), Some(&probe), &cfg).unwrap();
    assert_eq!(det.max_seq_len, 200);
    assert_eq!(sortedCapability(nums(& det.capabilities, & crate::c::batch_size_capability::batch_sizeCapability())), vec![2, 4]);
    assert_eq!(
        sortedCapability(nums(& det.capabilities, & crate::c::tile_size::tile_size())), vec![24, 100, 200]
    );
}
