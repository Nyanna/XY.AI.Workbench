use crate::a::d_type_d::DTypeD;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_kernel::FixtureKernel;
use crate::d::kernel_enum::Kernel;
use crate::a::kernel_error::KernelError;
use crate::b::kernel_key::KernelKey;
use crate::g::kernel_register::KernelRegister;
use crate::b::kernel_source::KernelSource;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_compiler_kernel::MockCompilerKernel;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_kernel_fn::fixtureKernel;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::key_kernel::keyKernel;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::source_kernel::sourceKernel;
use std::result::Result::Err;
use std::sync::atomic::Ordering;

#[test]
fn dtype_checks_precede_compilation() {
    let f = fixtureKernel();
    f.reg.register_source(sourceKernel("scale")).unwrap();
    for d in [DTypeD::BF16, DTypeD::I64] {
        let mut k = keyKernel("scale");
        k.dtype = d;
        assert!(matches!(f.reg.get(& k), Err(KernelError::Unavailable(_))));
    }
    assert_eq!(f.compiler.calls.load(Ordering::SeqCst), 0);
}
