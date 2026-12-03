use crate::a::compute_capability::ComputeCapability;
use crate::t::resident_fixtures::real_gpu::real_gpu;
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
