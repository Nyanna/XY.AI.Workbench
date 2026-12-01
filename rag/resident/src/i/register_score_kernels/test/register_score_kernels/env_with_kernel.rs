use crate::b::compile_request::CompileRequest;
use crate::a::compute_capability::ComputeCapability;
use crate::a::device_handle::DeviceHandle;
#[cfg(test)]
use crate::i::register_score_kernels::register_score_kernels::tests::env_kernel::EnvKernel;
use crate::a::kernel_error::KernelError;
use crate::g::kernel_register::KernelRegister;
use crate::d::library_kernel_source::LibraryKernelSource;
#[cfg(test)]
use crate::i::register_score_kernels::register_score_kernels::tests::mock_compiler_kernel_scoring::MockCompilerKernelScoring;
#[cfg(test)]
use crate::i::register_score_kernels::register_score_kernels::tests::mock_loader_kernel_scoring::MockLoaderKernelScoring;
use crate::g::create_default::a::impl_gpu_batch_compute_new::b::impl_gpu_batch_compute_try_new::a::library_kernel_source_fn::library_kernel_source_fn::library_kernel_source;
use crate::i::register_score_kernels::register_score_kernels::register_score_kernels;
use std::clone::Clone;
use std::option::Option::Some;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;

pub(crate) fn env_withKernel(register_kernels: bool) -> EnvKernel {
    let compiler = Arc::new(MockCompilerKernelScoring {
        requests: Mutex::new(Vec::new()),
    });
    let loader = Arc::new(MockLoaderKernelScoring {
        cc: Some(ComputeCapability::new(7, 5)),
    });
    let register = Arc::new(
        KernelRegister::new(
            DeviceHandle::Gpu(0),
            compiler.clone(),
            loader,
            library_kernel_source(),
        ),
    );
    if register_kernels {
        register_score_kernels(&register).unwrap();
    }
    EnvKernel { register, compiler }
}
