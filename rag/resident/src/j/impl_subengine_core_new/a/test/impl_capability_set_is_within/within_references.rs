use crate::c::capability_set::CapabilitySet;
use crate::a::device_kind::DeviceKind;
use crate::j::impl_subengine_core_new::a::cpu_reference::cpu_reference;
use crate::j::impl_subengine_core_new::a::gpu_reference::gpu_reference;
use crate::e::precision_capabilities::precision_capabilities::precision_capabilities;

#[test]
fn within_references() {
    assert!(precision_capabilities(DeviceKind::CpuKind).is_within(&cpu_reference()));
    assert!(precision_capabilities(DeviceKind::GpuKind).is_within(&gpu_reference()));
}
