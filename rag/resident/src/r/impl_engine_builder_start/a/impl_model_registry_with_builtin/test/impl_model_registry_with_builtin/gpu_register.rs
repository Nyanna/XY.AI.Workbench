use crate::a::arch_level::ArchLevel;
use crate::a::compute_capability::ComputeCapability;
use crate::a::d_type::DType;
use crate::a::device_handle::DeviceHandle;
use crate::a::kernel_error::KernelError;
use crate::g::kernel_register::KernelRegister;
use crate::b::kernel_source::KernelSource;
use crate::d::library_kernel_source::LibraryKernelSource;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::stub_compiler_subengine::StubCompilerSubengine;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::stub_loader_subengine::StubLoaderSubengine;
use crate::g::create_default::a::impl_gpu_batch_compute_new::b::impl_gpu_batch_compute_try_new::a::library_kernel_source_fn::library_kernel_source_fn::library_kernel_source;
use std::option::Option::None;
use std::option::Option::Some;
use std::sync::Arc;

pub(crate) fn gpu_register() -> Arc<KernelRegister> {
    let register = KernelRegister::new(
        DeviceHandle::Gpu(0),
        Arc::new(StubCompilerSubengine),
        Arc::new(StubLoaderSubengine {
            capability: Some(ArchLevel::Sm75.capability()),
        }),
        library_kernel_source(),
    );
    register
        .register_source(KernelSource {
            name: "test_kernel",
            body: "",
            entry: "test_entry",
            dtypes: &[DType::F32],
            precompiled: None,
        })
        .unwrap();
    Arc::new(register)
}
