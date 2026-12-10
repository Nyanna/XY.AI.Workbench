#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_kernel::FixtureKernel;
use crate::c::gpu_kernel::GpuKernel;
use crate::d::kernel::Kernel;
use crate::a::kernel_error::KernelError;
use crate::b::kernel_key::KernelKey;
use crate::g::kernel_register::KernelRegister;
use crate::b::kernel_source::KernelSource;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_compiler_kernel::MockCompilerKernel;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_kernel_fn::fixtureKernel;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::gpu_kernel_fn::gpuKernel;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::key_kernel::keyKernel;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::source_kernel::sourceKernel;
use std::sync::Arc;
use std::sync::atomic::Ordering;

#[test]
fn clear_drops_entries_and_recompiles() {
    let f = fixtureKernel();
    f.reg.register_source(sourceKernel("scale")).unwrap();
    let first = gpuKernel(f.reg.get(&keyKernel("scale")).unwrap());
    assert_eq!(f.reg.clear(), 1);
    assert_eq!(f.reg.clear(), 0);
    assert!(f.reg.is_empty());
    assert_eq!(first.key, keyKernel("scale"));
    let second = gpuKernel(f.reg.get(&keyKernel("scale")).unwrap());
    assert!(! Arc::ptr_eq(& first, & second));
    assert_eq!(f.compiler.calls.load(Ordering::SeqCst), 2);
}
