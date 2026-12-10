use crate::c::capability_set::CapabilitySet;
use crate::a::compute_capability::ComputeCapability;
use crate::e::cuda_backend::CudaBackend;
use crate::a::d_type::DType;
use crate::d::detected_capabilities::DetectedCapabilities;
use crate::b::gpu_device_info::GpuDeviceInfo;
use crate::q::gpu_device_manager::GpuDeviceManager;
use crate::p::gpu_subengine::GpuSubengine;
use crate::a::name::Name;
use crate::f::subengine::Subengine;
use crate::i::subengine_core::SubengineCore;
use crate::j::vram_manager::VramManager;
use crate::c::fp16::fp16;
use crate::c::fp32::fp32;
use crate::c::operands::operands;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::real_manager::real_manager;
use std::cmp::PartialOrd;

#[test]
fn the_device_manager_builds_a_subengine_for_the_real_card() {
    let (_backend, manager) = real_manager();
    assert!(! manager.devices().is_empty());
    let sub = manager.subengine(0).unwrap();
    assert_eq!(sub.name(), "gpu:0");
    assert_eq!(sub.compute_units(), manager.devices() [0].multiprocessors);
    let caps = &sub.detected().capabilities;
    assert!(caps.contains(& crate::c::operands::operands(), & crate::c::fp32::fp32()));
    let cc = manager.devices()[0].compute_capability;
    let has_half = (cc.major, cc.minor) >= (5, 3);
    assert_eq!(caps.contains(& crate::c::operands::operands(), & crate::c::fp16::fp16()), has_half);
    assert_eq!(sub.compute_dtype(), if has_half { DType::F16 } else { DType::F32 });
    assert!(! sub.vram().arenas_ready());
    assert!(! sub.core().is_active());
}
