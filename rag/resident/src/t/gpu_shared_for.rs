use crate::a::device_handle::DeviceHandle;
use crate::a::nvcc_compiler_nvcc::NvccCompilerNvcc;
use crate::b::driver_loader_driver::DriverLoaderDriver;
use crate::e::model_registry::ModelRegistry;
use crate::g::create_default::a::impl_gpu_batch_compute_new::b::impl_gpu_batch_compute_try_new::a::library_kernel_source_fn::library_kernel_source_fn::library_kernel_source;
use crate::g::kernel_register::KernelRegister;
use crate::h::queue_registrations::QueueRegistrations;
use crate::h::scope_resolver_registry::ScopeResolverRegistry;
use crate::i::gpu_shared::GpuShared;
use std::option::Option::None;
use std::path::Path;
use std::result::Result;
use std::result::Result::Ok;
use std::string::String;
use std::string::ToString;
use std::sync::Arc;

/// GPU dependencies with kernels JIT-compiled by nvcc and loaded into the primary context of
/// `ordinal`; `work_dir` receives the compiler's intermediate files.
pub(crate) fn gpu_shared_for(ordinal: u32, work_dir: &Path) -> Result<GpuShared, String> {
    let compiler = NvccCompilerNvcc::discover(work_dir)
        .ok_or_else(|| "nvcc not found under CUDA_HOME, CUDA_PATH or on the PATH".to_string())?;
    let loader = DriverLoaderDriver::new(ordinal)
        .map_err(|e| format!("gpu:{ordinal}: module loader: {e}"))?;
    Ok(GpuShared {
        kernels: Arc::new(KernelRegister::new(
            DeviceHandle::Gpu(ordinal),
            Arc::new(compiler),
            Arc::new(loader),
            library_kernel_source(),
        )),
        registry: Arc::new(ModelRegistry::with_builtin()),
        registrations: Arc::new(QueueRegistrations::new()),
        resolver: Arc::new(ScopeResolverRegistry::with_defaults()),
        cell_selector: None,
    })
}

#[cfg(test)]
#[path = "test/gpu_shared_for.rs"]
mod tests;
