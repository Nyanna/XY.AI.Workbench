use crate::b::compile_request::CompileRequest;
use crate::a::compute_capability::ComputeCapability;
use crate::a::device_handle::DeviceHandle;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::env_kernel::EnvKernel;
use crate::a::kernel_error::KernelError;
use crate::g::kernel_register::KernelRegister;
use crate::d::library_kernel_source::LibraryKernelSource;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_compiler_kernel_scoring::MockCompilerKernelScoring;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_loader_kernel_scoring::MockLoaderKernelScoring;
use crate::e::library_kernel_source_fn::library_kernel_source_fn::library_kernel_source;
use crate::i::register_score_kernels::register_score_kernels::register_score_kernels;
use std::clone::Clone;
use std::option::Option::Some;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;
use crate::a::device_handle::DeviceHandle::GpuHandle;

pub(crate) fn env_withKernel(register_kernels: bool) -> EnvKernel {
    let compiler = Arc::new(MockCompilerKernelScoring {
        requests: Mutex::new(Vec::new()),
    });
    let loader = Arc::new(MockLoaderKernelScoring {
        cc: Some(ComputeCapability::new(7, 5)),
    });
    let register = Arc::new(
        KernelRegister::new(
            GpuHandle(0),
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
