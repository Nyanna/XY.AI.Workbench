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
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::invalid_gpu::invalidGpu;
#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::lane_gpu::laneGpu;
#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::params::params;
use std::sync::atomic::Ordering;

#[test]
fn invalid_params_are_rejected_before_any_fetch() {
    let f = fixtureGpu::<8>();
    let mut lane = laneGpu();
    let ok = params(0, 2);
    let cases = [
        KernelParams { query_len: 0, ..ok },
        KernelParams { ring_cap: 0, ..ok },
        KernelParams { ring_cap: 1, ..ok },
        KernelParams {
            head: 0,
            tail: i32::MAX as u32 + 1,
            ring_cap: u32::MAX,
            ..ok
        },
        KernelParams {
            segment_count: 0,
            ..ok
        },
    ];
    for p in cases {
        invalidGpu(f.kernels.dense_dot(&mut lane, DType::F32, &p, 0));
        invalidGpu(f.kernels.fused_max_sim(&mut lane, DType::F16, &p, 0));
    }
    assert_eq!(f.compiler.calls.load(Ordering::SeqCst), 0);
    assert!(f.launcher.calls.lock().unwrap().is_empty());
    assert_eq!(f.kernels.launched(), 0);
}
