use crate::a::compute_capability::ComputeCapability;
use crate::a::device_handle::DeviceHandle;
use crate::g::kernel_register::KernelRegister;
use crate::d::library_kernel_source::LibraryKernelSource;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::stub_compiler_subengine::StubCompilerSubengine;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::stub_loader_subengine::StubLoaderSubengine;
use crate::e::library_kernel_source_fn::library_kernel_source_fn::library_kernel_source;
use std::option::Option::None;
use std::sync::Arc;
use crate::a::device_handle::DeviceHandle::CpuHandle;

pub(crate) fn cpu_register() -> Arc<KernelRegister> {
    Arc::new(
        KernelRegister::new(
            CpuHandle,
            Arc::new(StubCompilerSubengine),
            Arc::new(StubLoaderSubengine { capability: None }),
            library_kernel_source(),
        ),
    )
}
