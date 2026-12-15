use crate::b::compile_request::CompileRequest;
use crate::a::d_type::DTypeD;
use crate::i::register_score_kernels::a::entry_score_negl2::ENTRY_SCORE_NEGL2;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::env_kernel::EnvKernel;
use crate::a::kernel_score_negl2::KERNEL_SCORE_NEGL2;
use crate::d::kernel::Kernel;
use crate::a::kernel_error::KernelError;
use crate::g::kernel_register::KernelRegister;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_compiler_kernel_scoring::MockCompilerKernelScoring;
use crate::a::variant::Variant;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::env_kernel_fn::envKernel;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::variant_fn::variant;
use std::ops::Index;

#[test]
fn jit_source_carries_dim_and_no_tileKernel() {
    let e = envKernel();
    e.register.request(KERNEL_SCORE_NEGL2, DTypeD::F32, variant(4)).unwrap();
    let sources = e.compiler.requests.lock().unwrap();
    assert_eq!(sources.len(), 1);
    assert!(sources[0].source.contains("#define DIM 4"));
    assert!(! sources[0].source.contains("#define TILE"));
    assert!(sources[0].source.contains(ENTRY_SCORE_NEGL2));
}
