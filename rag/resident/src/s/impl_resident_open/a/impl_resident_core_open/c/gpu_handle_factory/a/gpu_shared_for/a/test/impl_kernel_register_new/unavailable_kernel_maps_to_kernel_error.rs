use crate::a::compute_capability::ComputeCapability;
use crate::a::d_type::DTypeD;
use crate::a::device_handle::DeviceHandle;
use crate::d::event::Event;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_gpu::FixtureGpu;
use crate::d::gpu_kernel_error::GpuKernelError;
use crate::h::gpu_kernels::GpuKernels;
use crate::a::kernel_error::KernelError;
use crate::a::kernel_params::KernelParams;
use crate::e::lane::Lane;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_on::fixture_on;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::lane_gpu::laneGpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::params::params;
use std::option::Option::None;
use crate::a::device_handle::DeviceHandle::CpuHandle;

#[test]
fn unavailable_kernel_maps_to_kernel_error() {
    let f = fixture_on::<8>(CpuHandle, None);
    let mut lane = laneGpu();
    let err = f.kernels.dense_dot(&mut lane, DTypeD::F32, &params(0, 2), 0).unwrap_err();
    assert!(matches!(err, GpuKernelError::Kernel(KernelError::Unavailable(_))));
    assert_eq!(f.kernels.launched(), 0);
}
