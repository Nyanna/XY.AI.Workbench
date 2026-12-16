use crate::a::arch_level::ArchLevel;
use crate::a::compute_capability::ComputeCapability;
use crate::b::gpu_device_info::GpuDeviceInfo;
use crate::q::gpu_device_manager::GpuDeviceManager;
use crate::i::gpu_shared::GpuShared;
use crate::g::kernel_register::KernelRegister;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::real_gpu::real_gpu;
use std::iter::Iterator;

#[test]
fn device_zero_is_a_turing_card_with_jit_arch_sm_75() {
    let (shared, manager) = real_gpu();
    let info = manager
        .devices()
        .iter()
        .find(|d| d.ordinal == 0)
        .expect("device 0 is usable");
    assert_eq!(info.compute_capability, ComputeCapability { major : 7, minor : 5 });
    assert_eq!(info.compute_capability.jit_arch(), "sm_75");
    let arch = shared
        .kernels
        .target_arch()
        .expect("the kernel register knows the device");
    assert_eq!(arch.jit_arch(), "sm_75");
}
