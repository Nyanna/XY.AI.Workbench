use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::capturing_compiler::CapturingCompiler;
use crate::a::d_type::DTypeD;
use crate::a::device_handle::DeviceHandle;
use crate::d::event::Event;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_gpu::FixtureGpu;
use crate::d::gpu_kernel_error::GpuKernelError;
use crate::h::gpu_kernels::GpuKernels;
use crate::a::kernel_params::KernelParams;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::a::lane_kind::LaneKind;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_stream_gpu::MockStreamGpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_gpu_fn::fixtureGpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::invalid_gpu::invalidGpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::params::params;
use std::boxed::Box;
use std::option::Option::Some;
use std::sync::atomic::Ordering;
use crate::a::device_handle::DeviceHandle::GpuHandle;
use crate::a::lane_kind::LaneKind::Query;

#[test]
fn small_param_block_is_rejected() {
    let f = fixtureGpu::<8>();
    let mut cfg = LaneConfig::preset(Query, GpuHandle(0));
    cfg.param_block_size = 64;
    let mut lane = Lane::new(cfg, Some(Box::new(MockStreamGpu)));
    invalidGpu(f.kernels.dense_dot(&mut lane, DTypeD::F32, &params(0, 1), 0));
    assert_eq!(f.compiler.calls.load(Ordering::SeqCst), 0);
}
