#[cfg(test)]
use crate::i::impl_kernel_register_is_empty::tests::fixture_kernel::FixtureKernel;
use crate::a::kernel_error::KernelError;
use crate::g::kernel_register::KernelRegister;
use crate::b::kernel_source::KernelSource;
#[cfg(test)]
use crate::i::impl_kernel_register_is_empty::tests::fixture_kernel_fn::fixtureKernel;
#[cfg(test)]
use crate::i::impl_kernel_register_is_empty::tests::source_kernel::sourceKernel;
use std::result::Result::Err;

#[test]
fn duplicate_source_rejected() {
    let f = fixtureKernel();
    f.reg.register_source(sourceKernel("scale")).unwrap();
    assert!(
        matches!(f.reg.register_source(sourceKernel("scale")),
        Err(KernelError::Unavailable(_)))
    );
}
