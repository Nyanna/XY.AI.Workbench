use crate::c::capability_set::CapabilitySet;
use crate::a::device_kind::DeviceKind;
use crate::a::name::Name;
use crate::c::batch_size_capability::batch_sizeCapability;
use crate::f::detect_capabilities::a::builtin_catalog::builtin_catalog;
use crate::j::impl_subengine_core_new::a::cpu_reference::cpu_reference;
use crate::c::fp16_storage_fp32_compute::fp16_storage_fp32_compute;
use crate::c::fp32::fp32;
use crate::j::impl_subengine_core_new::a::gpu_reference::gpu_reference;
#[cfg(test)]
use crate::j::impl_subengine_core_new::a::impl_capability_set_is_within::tests::has::has;
use crate::c::int8::int8;
use crate::c::int8_vnni::int8_vnni;
use crate::c::operands::operands;
use crate::c::scoring_fn::scoring;
use crate::c::thread_count::thread_count;
use crate::c::tile_size::tile_size;

#[test]
fn builtin_catalog_contents() {
    let cpu = builtin_catalog(DeviceKind::Cpu);
    assert!(has(& cpu, crate::c::operands::operands(), crate::c::fp32::fp32()));
    assert!(has(& cpu, crate::c::operands::operands(), crate::c::fp16_storage_fp32_compute::fp16_storage_fp32_compute()));
    assert!(has(& cpu, crate::c::scoring_fn::scoring(), crate::c::fp32::fp32()));
    assert!(has(& cpu, crate::c::scoring_fn::scoring(), crate::c::int8::int8()));
    assert!(has(& cpu, crate::c::scoring_fn::scoring(), crate::c::int8_vnni::int8_vnni()));
    assert_eq!(cpu, cpu_reference());
    let gpu = builtin_catalog(DeviceKind::Gpu);
    assert_eq!(gpu, gpu_reference());
    for axis in [crate::c::batch_size_capability::batch_sizeCapability(), crate::c::tile_size::tile_size(), crate::c::thread_count::thread_count()] {
        assert!(cpu.values(& axis).is_none());
        assert!(gpu.values(& axis).is_none());
    }
}
