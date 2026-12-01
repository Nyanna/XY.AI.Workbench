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
use crate::i::impl_kernel_register_is_empty::tests::mock_compiler_kernel::MockCompilerKernel;
#[cfg(test)]
use crate::i::impl_kernel_register_is_empty::tests::fixture_with_kernel::fixture_withKernel;
#[cfg(test)]
use crate::i::impl_kernel_register_is_empty::tests::key_kernel::keyKernel;
#[cfg(test)]
use crate::i::impl_kernel_register_is_empty::tests::ok_image::ok_image;
#[cfg(test)]
use crate::i::impl_kernel_register_is_empty::tests::source_kernel::sourceKernel;
use std::boxed::Box;
use std::convert::Into;
use std::option::Option::Some;
use std::result::Result::Err;
use std::sync::atomic::Ordering;

#[test]
fn cubin_fallback_failure_is_load_error_and_not_cached() {
    let f = fixture_withKernel(
        DeviceHandle::Gpu(0),
        Some(ComputeCapability::new(7, 5)),
        Box::new(ok_image),
        Box::new(|_, _| Err(LoadFailure::PtxRejected("no".into()))),
    );
    f.reg.register_source(sourceKernel("scale")).unwrap();
    let e = f.reg.get(&keyKernel("scale")).unwrap_err();
    assert!(matches!(e, KernelError::ModuleLoadError(_)));
    assert_eq!(f.reg.len(), 0);
    let _ = f.reg.get(&keyKernel("scale"));
    assert_eq!(f.compiler.calls.load(Ordering::SeqCst), 4);
}
