use crate::b::code_image::CodeImage;
use crate::a::compute_capability::ComputeCapability;
use crate::a::device_handle::DeviceHandle;
#[cfg(test)]
use crate::i::impl_kernel_register_is_empty::tests::fixture_kernel::FixtureKernel;
use crate::d::kernel::Kernel;
use crate::a::kernel_error::KernelError;
use crate::b::kernel_key::KernelKey;
use crate::g::kernel_register::KernelRegister;
use crate::b::kernel_source::KernelSource;
use crate::a::load_failure::LoadFailure;
#[cfg(test)]
use crate::i::impl_kernel_register_is_empty::tests::fixture_with_kernel::fixture_withKernel;
#[cfg(test)]
use crate::i::impl_kernel_register_is_empty::tests::key_kernel::keyKernel;
#[cfg(test)]
use crate::i::impl_kernel_register_is_empty::tests::ok_image::ok_image;
#[cfg(test)]
use crate::i::impl_kernel_register_is_empty::tests::source_kernel::sourceKernel;
use std::boxed::Box;
use std::cmp::PartialEq;
use std::convert::Into;
use std::option::Option::Some;
use std::result::Result::Err;

#[test]
fn load_failure_mapping() {
    let f = fixture_withKernel(
        DeviceHandle::Gpu(0),
        Some(ComputeCapability::new(7, 5)),
        Box::new(ok_image),
        Box::new(|_, sym| {
            if sym == "k" {
                Err(LoadFailure::MissingSymbol(sym.into()))
            } else {
                Err(LoadFailure::Other("boom".into()))
            }
        }),
    );
    f.reg.register_source(sourceKernel("a")).unwrap();
    assert_eq!(
        f.reg.get(& keyKernel("a")).unwrap_err(), KernelError::MissingFunction { kernel : "a"
        .into(), symbol : "k".into() }
    );
    let mut other = sourceKernel("b");
    other.entry = "z";
    f.reg.register_source(other).unwrap();
    assert_eq!(
        f.reg.get(& keyKernel("b")).unwrap_err(), KernelError::ModuleLoadError("boom".into())
    );
}
