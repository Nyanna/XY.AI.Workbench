use crate::a::d_type::DType;
#[cfg(test)]
use crate::i::impl_kernel_register_is_empty::tests::fixture_kernel::FixtureKernel;
use crate::d::kernel::Kernel;
use crate::a::kernel_error::KernelError;
use crate::b::kernel_key::KernelKey;
use crate::e::kernel_provider::KernelProvider;
use crate::g::kernel_register::KernelRegister;
use crate::b::kernel_source::KernelSource;
#[cfg(test)]
use crate::i::impl_kernel_register_is_empty::tests::fixture_kernel_fn::fixtureKernel;
#[cfg(test)]
use crate::i::impl_kernel_register_is_empty::tests::key_kernel::keyKernel;
#[cfg(test)]
use crate::i::impl_kernel_register_is_empty::tests::source_kernel::sourceKernel;
use std::ops::Deref;

#[test]
fn residency_follows_compiled_slots() {
    let f = fixtureKernel();
    f.reg.register_source(sourceKernel("scale")).unwrap();
    assert!(! f.reg.is_resident("scale", DType::F32));
    f.reg.get(&keyKernel("scale")).unwrap();
    assert!(f.reg.is_resident("scale", DType::F32));
    assert!(! f.reg.is_resident("scale", DType::F16));
    assert!(! f.reg.is_resident("other", DType::F32));
    assert!(KernelProvider::is_resident(&* f.reg, "scale", DType::F32));
    f.reg.clear();
    assert!(! f.reg.is_resident("scale", DType::F32));
}
