use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::call_gpu::CallGpu;
use crate::a::d_type::DTypeD;
use crate::a::device_handle::DeviceHandle;
use crate::d::event::Event;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_gpu::FixtureGpu;
use crate::d::gpu_kernel_error::GpuKernelError;
use crate::h::gpu_kernels::GpuKernels;
use crate::a::kernel_params::KernelParams;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::c::lane_error::LaneError;
use crate::a::lane_kind::LaneKind;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_launcher_gpu::MockLauncherGpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_gpu_fn::fixtureGpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::params::params;
use std::option::Option::None;
use crate::a::device_handle::DeviceHandle::GpuHandle;
use crate::a::lane_kind::LaneKind::Query;

#[test]
fn lane_without_stream_counts_the_batch() {
    let f = fixtureGpu::<8>();
    let mut lane = Lane::new(
        LaneConfig::preset(Query, GpuHandle(0)),
        None,
    );
    let err = f.kernels.dense_dot(&mut lane, DTypeD::F32, &params(0, 2), 0).unwrap_err();
    assert_eq!(err, GpuKernelError::Lane(LaneError::NoStreamBackend));
    assert_eq!(f.kernels.launched(), 1);
    assert_eq!(f.launcher.calls.lock().unwrap().len(), 1);
}
