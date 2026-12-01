#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::capturing_compiler::CapturingCompiler;
use crate::a::d_type::DType;
use crate::a::device_handle::DeviceHandle;
use crate::d::event::Event;
#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::fixture_gpu::FixtureGpu;
use crate::d::gpu_kernel_error::GpuKernelError;
use crate::h::gpu_kernels::GpuKernels;
use crate::a::kernel_params::KernelParams;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::a::lane_kind::LaneKind;
#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::mock_stream_gpu::MockStreamGpu;
#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::fixture_gpu_fn::fixtureGpu;
#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::invalid_gpu::invalidGpu;
#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::params::params;
use std::boxed::Box;
use std::option::Option::Some;
use std::sync::atomic::Ordering;

#[test]
fn small_param_block_is_rejected() {
    let f = fixtureGpu::<8>();
    let mut cfg = LaneConfig::preset(LaneKind::Query, DeviceHandle::Gpu(0));
    cfg.param_block_size = 64;
    let mut lane = Lane::new(cfg, Some(Box::new(MockStreamGpu)));
    invalidGpu(f.kernels.dense_dot(&mut lane, DType::F32, &params(0, 1), 0));
    assert_eq!(f.compiler.calls.load(Ordering::SeqCst), 0);
}
