use crate::a::compute_capability::ComputeCapability;
use crate::a::device_handle::DeviceHandle;
use crate::g::kernel_register::KernelRegister;
use crate::d::library_kernel_source::LibraryKernelSource;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::stub_compiler_subengine::StubCompilerSubengine;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::stub_loader_subengine::StubLoaderSubengine;
use crate::g::create_default::a::impl_gpu_batch_compute_new::b::impl_gpu_batch_compute_try_new::a::library_kernel_source_fn::library_kernel_source_fn::library_kernel_source;
use std::option::Option::None;
use std::sync::Arc;

pub(crate) fn cpu_register() -> Arc<KernelRegister> {
    Arc::new(
        KernelRegister::new(
            DeviceHandle::Cpu,
            Arc::new(StubCompilerSubengine),
            Arc::new(StubLoaderSubengine { capability: None }),
            library_kernel_source(),
        ),
    )
}
