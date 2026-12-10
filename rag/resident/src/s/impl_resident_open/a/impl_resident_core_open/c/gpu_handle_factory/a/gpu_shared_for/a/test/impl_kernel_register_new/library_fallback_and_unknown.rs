#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_kernel::FixtureKernel;
use crate::c::gpu_kernel::GpuKernel;
use crate::d::kernel::Kernel;
use crate::a::kernel_error::KernelError;
use crate::b::kernel_key::KernelKey;
use crate::g::kernel_register::KernelRegister;
use crate::b::kernel_source::KernelSource;
use crate::c::lib_kernel_entry::LibKernelEntry;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_kernel_fn::fixtureKernel;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::key_kernel::keyKernel;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::source_kernel::sourceKernel;
use std::string::ToString;

#[test]
fn library_fallback_and_unknown() {
    let f = fixtureKernel();
    match f.reg.get(&keyKernel("matmul")).unwrap() {
        Kernel::Library(e) => assert_eq!(e.name, "matmul"),
        _ => panic!("expected library kernel"),
    }
    assert_eq!(f.reg.len(), 0);
    assert_eq!(
        f.reg.get(& keyKernel("nope")).unwrap_err(), KernelError::UnknownKernel("nope"
        .to_string())
    );
    f.reg.register_source(sourceKernel("add")).unwrap();
    assert!(matches!(f.reg.get(& keyKernel("add")).unwrap(), Kernel::Gpu(_)));
}
