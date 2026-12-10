use crate::a::d_type::DType;
use crate::d::event::Event;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_gpu::FixtureGpu;
use crate::d::gpu_kernel_error::GpuKernelError;
use crate::h::gpu_kernels::GpuKernels;
use crate::a::kernel_dense_dot::KERNEL_DENSE_DOT;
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
use std::ops::DerefMut;
use std::option::Option::None;
use std::option::Option::Some;
use std::string::ToString;

#[test]
fn launcher_error_keeps_cause_and_counter() {
    let f = fixtureGpu::<8>();
    let mut lane = laneGpu();
    let p = params(0, 3);
    *f.launcher.fail.lock().unwrap() = Some(
        "CUDA_ERROR_LAUNCH_OUT_OF_RESOURCES".to_string(),
    );
    let err = f.kernels.dense_dot(&mut lane, DType::F32, &p, 0).unwrap_err();
    assert_eq!(
        err, GpuKernelError::Launch { kernel : KERNEL_DENSE_DOT, grid : 3, block : 128,
        cause : "CUDA_ERROR_LAUNCH_OUT_OF_RESOURCES".to_string(), }
    );
    assert!(err.to_string().contains("CUDA_ERROR_LAUNCH_OUT_OF_RESOURCES"));
    assert_eq!(f.kernels.launched(), 0);
    *f.launcher.fail.lock().unwrap() = None;
    f.kernels.dense_dot(&mut lane, DType::F32, &p, 0).unwrap();
    assert_eq!(f.kernels.launched(), 1);
}
