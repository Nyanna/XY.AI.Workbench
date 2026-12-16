use crate::a::compute_capability::ComputeCapability;
use crate::a::d_type_d::DTypeD;
use crate::d::event::Event;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_gpu::FixtureGpu;
use crate::d::gpu_kernel_error::GpuKernelError;
use crate::h::gpu_kernels::GpuKernels;
use crate::a::kernel_error::KernelError;
use crate::a::kernel_params::KernelParams;
use crate::e::lane::Lane;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_on::fixture_on;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::lane_gpu::laneGpu;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::params::params;
use crate::a::device_handle::DeviceHandle::Cpu;
use std::option::Option::None;

#[test]
fn unavailable_kernel_maps_to_kernel_error() {
    let f = fixture_on::<8>(Cpu, None);
    let mut lane = laneGpu();
    let err = f.kernels.dense_dot(&mut lane, DTypeD::F32, &params(0, 2), 0).unwrap_err();
    assert!(matches!(err, GpuKernelError::Kernel(KernelError::Unavailable(_))));
    assert_eq!(f.kernels.launched(), 0);
}
