use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::call_gpu::CallGpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::capturing_compiler::CapturingCompiler;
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
use std::sync::atomic::Ordering;

#[test]
fn bf16_is_unsupported_and_nothing_is_fetched() {
    let f = fixtureGpu::<8>();
    let mut lane = laneGpu();
    let p = params(0, 2);
    for r in [
        f.kernels.dense_dot(&mut lane, DTypeD::BF16, &p, 0),
        f.kernels.fused_max_sim(&mut lane, DTypeD::BF16, &p, 0),
    ] {
        assert_eq!(r.unwrap_err(), GpuKernelError::UnsupportedDType(DTypeD::BF16));
    }
    let bad = KernelParams { query_len: 0, ..p };
    assert_eq!(
        f.kernels.dense_dot(& mut lane, DTypeD::U8, & bad, 0).unwrap_err(),
        GpuKernelError::UnsupportedDType(DTypeD::U8)
    );
    assert_eq!(f.compiler.calls.load(Ordering::SeqCst), 0);
    assert!(f.launcher.calls.lock().unwrap().is_empty());
    assert_eq!(f.kernels.launched(), 0);
}
