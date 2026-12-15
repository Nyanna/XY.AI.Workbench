use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::call_gpu::CallGpu;
use crate::a::d_type::DTypeD;
use crate::d::event::Event;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_gpu::FixtureGpu;
use crate::d::gpu_kernel_error::GpuKernelError;
use crate::h::gpu_kernels::GpuKernels;
use crate::a::kernel_params::KernelParams;
use crate::e::lane::Lane;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_launcher_gpu::MockLauncherGpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_gpu_fn::fixtureGpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::lane_gpu::laneGpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::params::params;
use std::clone::Clone;
use std::sync::Arc;
use std::vec::Vec;
use std::thread::spawn;

#[test]
fn concurrent_calls_get_distinct_batch_numbers() {
    let f = Arc::new(fixtureGpu::<8>());
    let mut handles = Vec::new();
    for _ in 0..4 {
        let f = f.clone();
        handles
            .push(
                spawn(move || {
                    let mut lane = laneGpu();
                    for _ in 0..25 {
                        f.kernels
                            .dense_dot(&mut lane, DTypeD::F32, &params(0, 2), u64::MAX)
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
