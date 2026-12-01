#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::call_gpu::CallGpu;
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
use std::clone::Clone;
use std::sync::Arc;
use std::vec::Vec;

#[test]
fn concurrent_calls_get_distinct_batch_numbers() {
    let f = Arc::new(fixtureGpu::<8>());
    let mut handles = Vec::new();
    for _ in 0..4 {
        let f = f.clone();
        handles
            .push(
                std::thread::spawn(move || {
                    let mut lane = laneGpu();
                    for _ in 0..25 {
                        f.kernels
                            .dense_dot(&mut lane, DType::F32, &params(0, 2), u64::MAX)
                            .unwrap();
                    }
                }),
            );
    }
    for h in handles {
        h.join().unwrap();
    }
    assert_eq!(f.kernels.launched(), 100);
    assert_eq!(f.launcher.calls.lock().unwrap().len(), 100);
}
