use crate::b::code_image::CodeImage;
#[cfg(test)]
use crate::i::impl_kernel_register_is_empty::tests::compile_fn::CompileFn;
use crate::b::compile_request::CompileRequest;
use crate::a::compiler_error::CompilerError;
use crate::a::compute_capability::ComputeCapability;
use crate::a::device_handle::DeviceHandle;
#[cfg(test)]
use crate::i::impl_kernel_register_is_empty::tests::fixture_kernel::FixtureKernel;
use crate::g::kernel_register::KernelRegister;
use crate::d::library_kernel_source::LibraryKernelSource;
use crate::a::load_failure::LoadFailure;
#[cfg(test)]
use crate::i::impl_kernel_register_is_empty::tests::load_fn::LoadFn;
#[cfg(test)]
use crate::i::impl_kernel_register_is_empty::tests::mock_compiler_kernel::MockCompilerKernel;
#[cfg(test)]
use crate::i::impl_kernel_register_is_empty::tests::mock_loader_kernel::MockLoaderKernel;
use crate::g::create_default::a::impl_gpu_batch_compute_new::b::impl_gpu_batch_compute_try_new::a::library_kernel_source_fn::library_kernel_source_fn::library_kernel_source;
use std::boxed::Box;
use std::clone::Clone;
use std::option::Option;
use std::sync::Arc;
use std::sync::Mutex as StdMutex;
use std::sync::Mutex;
use std::sync::atomic::AtomicUsize;
use std::vec::Vec;

pub(crate) fn fixture_withKernel(
    device: DeviceHandle,
    cc: Option<ComputeCapability>,
    c: Box<CompileFn>,
    l: Box<LoadFn>,
) -> FixtureKernel {
    let compiler = Arc::new(MockCompilerKernel {
        calls: AtomicUsize::new(0),
        requests: StdMutex::new(Vec::new()),
        f: c,
    });
    let loader = Arc::new(MockLoaderKernel {
        cc,
        calls: AtomicUsize::new(0),
        f: l,
    });
    let reg = Arc::new(
        KernelRegister::new(
            device,
            compiler.clone(),
            loader.clone(),
            crate::g::create_default::a::impl_gpu_batch_compute_new::b::impl_gpu_batch_compute_try_new::a::library_kernel_source_fn::library_kernel_source_fn::library_kernel_source(),
        ),
    );
    FixtureKernel { reg, compiler, loader }
}
