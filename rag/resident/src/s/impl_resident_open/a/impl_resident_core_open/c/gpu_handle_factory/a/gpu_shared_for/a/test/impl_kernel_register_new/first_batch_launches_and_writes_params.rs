#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::call_gpu::CallGpu;
use crate::a::d_type::DType;
use crate::d::event::Event;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_gpu::FixtureGpu;
use crate::d::gpu_kernel_error::GpuKernelError;
use crate::h::gpu_kernels::GpuKernels;
use crate::a::kernel_params::KernelParams;
use crate::e::lane::Lane;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_launcher_gpu::MockLauncherGpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_gpu_fn::fixtureGpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::lane_gpu::laneGpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::params::params;
use std::ops::Index;

#[test]
fn first_batch_launches_and_writes_params() {
    let f = fixtureGpu::<8>();
    let mut lane = laneGpu();
    lane.params_mut()[100] = 0xAB;
    let p = params(0, 5);
    f.kernels.dense_dot(&mut lane, DType::F32, &p, 0).unwrap();
    assert_eq!(f.kernels.launched(), 1);
    let calls = f.launcher.calls.lock().unwrap();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].symbol, "xy_dense_dot");
    assert_eq!(calls[0].paramsGpu, p.to_bytes().to_vec());
    assert_eq!(& lane.params() [..72], & p.to_bytes() [..]);
    assert_eq!(lane.params() [100], 0xAB);
    assert_eq!(lane.params().len(), 256);
}
