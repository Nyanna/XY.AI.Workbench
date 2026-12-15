use crate::a::arch_level::ArchLevel;
use crate::a::compute_capability::ComputeCapability;
use crate::a::d_type::DTypeD;
use crate::a::device_handle::DeviceHandle;
use crate::a::kernel_error::KernelError;
use crate::g::kernel_register::KernelRegister;
use crate::b::kernel_source::KernelSource;
use crate::d::library_kernel_source::LibraryKernelSource;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::stub_compiler_subengine::StubCompilerSubengine;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::stub_loader_subengine::StubLoaderSubengine;
use crate::e::library_kernel_source_fn::library_kernel_source_fn::library_kernel_source;
use std::option::Option::None;
use std::option::Option::Some;
use std::sync::Arc;
use crate::a::arch_level::ArchLevel::Sm75;
use crate::a::device_handle::DeviceHandle::GpuHandle;

pub(crate) fn gpu_register() -> Arc<KernelRegister> {
    let register = KernelRegister::new(
        GpuHandle(0),
        Arc::new(StubCompilerSubengine),
        Arc::new(StubLoaderSubengine {
            capability: Some(Sm75.capability()),
        }),
        library_kernel_source(),
    );
    register
        .register_source(KernelSource {
            name: "test_kernel",
            body: "",
            entry: "test_entry",
            dtypes: &[DTypeD::F32],
            precompiled: None,
        })
        .unwrap();
    Arc::new(register)
}
