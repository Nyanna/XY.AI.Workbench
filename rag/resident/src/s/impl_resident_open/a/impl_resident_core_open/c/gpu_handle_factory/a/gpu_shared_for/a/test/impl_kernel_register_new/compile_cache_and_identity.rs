use crate::a::code_kind::CodeKind;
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
use crate::a::variant::Variant;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_kernel_fn::fixtureKernel;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::gpu_kernel_fn::gpuKernel;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::key_kernel::keyKernel;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::source_kernel::sourceKernel;
use std::option::Option::Some;
use std::sync::Arc;
use std::sync::atomic::Ordering;

#[test]
fn compile_cache_and_identity() {
    let f = fixtureKernel();
    f.reg.register_source(sourceKernel("scale")).unwrap();
    let a = gpuKernel(f.reg.get(&keyKernel("scale")).unwrap());
    let b = gpuKernel(f.reg.get(&keyKernel("scale")).unwrap());
    assert!(Arc::ptr_eq(& a, & b));
    assert_eq!(a.key, keyKernel("scale"));
    assert_eq!(a.image_kind, CodeKind::Ptx);
    assert_eq!(f.compiler.calls.load(Ordering::SeqCst), 1);
    assert_eq!(f.reg.len(), 1);
    assert!(! f.reg.is_empty());
    let mut k2 = keyKernel("scale");
    k2.variant = Variant {
        dim: Some(384),
        tile: Some(16),
    };
    let c = gpuKernel(f.reg.get(&k2).unwrap());
    assert!(! Arc::ptr_eq(& a, & c));
    assert_eq!(f.reg.len(), 2);
}
