#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::call_gpu::CallGpu;
#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::capturing_compiler::CapturingCompiler;
use crate::a::d_type::DType;
use crate::d::event::Event;
#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::fixture_gpu::FixtureGpu;
use crate::d::gpu_kernel_error::GpuKernelError;
use crate::h::gpu_kernels::GpuKernels;
use crate::a::kernel_params::KernelParams;
use crate::e::lane::Lane;
#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::mock_launcher_gpu::MockLauncherGpu;
#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::fixture_gpu_fn::fixtureGpu;
#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::lane_gpu::laneGpu;
#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::params::params;
use std::sync::atomic::Ordering;

#[test]
fn bf16_is_unsupported_and_nothing_is_fetched() {
    let f = fixtureGpu::<8>();
    let mut lane = laneGpu();
    let p = params(0, 2);
    for r in [
        f.kernels.dense_dot(&mut lane, DType::BF16, &p, 0),
        f.kernels.fused_max_sim(&mut lane, DType::BF16, &p, 0),
    ] {
        assert_eq!(r.unwrap_err(), GpuKernelError::UnsupportedDType(DType::BF16));
    }
    let bad = KernelParams { query_len: 0, ..p };
    assert_eq!(
        f.kernels.dense_dot(& mut lane, DType::U8, & bad, 0).unwrap_err(),
        GpuKernelError::UnsupportedDType(DType::U8)
    );
    assert_eq!(f.compiler.calls.load(Ordering::SeqCst), 0);
    assert!(f.launcher.calls.lock().unwrap().is_empty());
    assert_eq!(f.kernels.launched(), 0);
}
