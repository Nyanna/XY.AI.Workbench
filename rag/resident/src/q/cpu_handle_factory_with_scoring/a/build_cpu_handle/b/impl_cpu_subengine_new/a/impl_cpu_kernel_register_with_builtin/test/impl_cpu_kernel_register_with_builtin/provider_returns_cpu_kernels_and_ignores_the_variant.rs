use crate::d::cpu_kernel_register::CpuKernelRegister;
use crate::a::d_type_d::DTypeD;
use crate::a::kernel_error::KernelError;
use crate::e::kernel_provider::KernelProvider;
use crate::a::variant::Variant;
use crate::q::cpu_handle_factory_with_scoring::a::build_cpu_handle::b::impl_cpu_subengine_new::a::impl_cpu_kernel_register_with_builtin::impl_cpu_kernel_register_with_builtin::tests::run_kernel::run_kernel;
use crate::d::kernel_enum::Kernel::Cpu;
use std::convert::AsRef;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;

#[test]
fn provider_returns_cpu_kernels_and_ignores_the_variant() {
    let register = CpuKernelRegister::with_builtin();
    let variant = Variant {
        dim: Some(8),
        tile: None,
    };
    let kernel = KernelProvider::request(&register, "score_dot", DTypeD::F32, variant)
        .unwrap();
    let Cpu(k) = kernel else { panic!("expected a cpu kernel") };
    assert_eq!(run_kernel(k.as_ref(), & [1.0, 2.0], & [3.0, 4.0], 2), vec![11.0]);
    assert!(
        matches!(KernelProvider::request(& register, "score_dot", DTypeD::F16, variant),
        Err(KernelError::UnknownKernel(_)))
    );
}
