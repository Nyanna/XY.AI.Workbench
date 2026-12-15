use crate::a::d_type::DTypeD;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_kernel::FixtureKernel;
use crate::d::kernel::Kernel;
use crate::a::kernel_error::KernelError;
use crate::b::kernel_key::KernelKey;
use crate::e::kernel_provider::KernelProvider;
use crate::g::kernel_register::KernelRegister;
use crate::b::kernel_source::KernelSource;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_kernel_fn::fixtureKernel;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::key_kernel::keyKernel;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::source_kernel::sourceKernel;
use std::ops::Deref;

#[test]
fn residency_follows_compiled_slots() {
    let f = fixtureKernel();
    f.reg.register_source(sourceKernel("scale")).unwrap();
    assert!(! f.reg.is_resident("scale", DTypeD::F32));
    f.reg.get(&keyKernel("scale")).unwrap();
    assert!(f.reg.is_resident("scale", DTypeD::F32));
    assert!(! f.reg.is_resident("scale", DTypeD::F16));
    assert!(! f.reg.is_resident("other", DTypeD::F32));
    assert!(KernelProvider::is_resident(&* f.reg, "scale", DTypeD::F32));
    f.reg.clear();
    assert!(! f.reg.is_resident("scale", DTypeD::F32));
}
