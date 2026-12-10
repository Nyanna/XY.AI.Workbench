use crate::a::d_type::DType;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::env_kernel::EnvKernel;
use crate::c::gpu_kernel::GpuKernel;
use crate::a::kernel_score_dot::KERNEL_SCORE_DOT;
use crate::a::kernel_score_negl2::KERNEL_SCORE_NEGL2;
use crate::d::kernel::Kernel;
use crate::a::kernel_error::KernelError;
use crate::g::kernel_register::KernelRegister;
use crate::a::variant::Variant;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::env_with_kernel::env_withKernel;
use crate::i::register_score_kernels::register_score_kernels::register_score_kernels;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::variant_fn::variant;
use std::result::Result::Err;
use std::result::Result::Ok;

#[test]
fn register_adds_two_sources_and_rejects_a_second_call() {
    let e = env_withKernel(false);
    register_score_kernels(&e.register).unwrap();
    for name in [KERNEL_SCORE_DOT, KERNEL_SCORE_NEGL2] {
        for dtype in [DType::F32, DType::F16] {
            assert!(
                matches!(e.register.request(name, dtype, variant(8)), Ok(Kernel::Gpu(_)))
            );
        }
        assert!(
            matches!(e.register.request(name, DType::BF16, variant(8)),
            Err(KernelError::Unavailable(_)))
        );
    }
    assert!(
        matches!(register_score_kernels(& e.register), Err(KernelError::Unavailable(_)))
    );
}
