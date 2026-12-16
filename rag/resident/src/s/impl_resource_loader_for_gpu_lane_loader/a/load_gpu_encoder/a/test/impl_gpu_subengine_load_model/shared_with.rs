use crate::i::gpu_shared::GpuShared;
use crate::g::kernel_register::KernelRegister;
use crate::d::library_kernel_source::LibraryKernelSource;
use crate::e::model_registry::ModelRegistry;
use crate::h::queue_registrations::QueueRegistrations;
use crate::h::scope_resolver_registry::ScopeResolverRegistry;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::stub_compiler_fixture::StubCompilerFixture;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::stub_loader_fixture::StubLoaderFixture;
use crate::e::library_kernel_source_fn::library_kernel_source_fn::library_kernel_source;
use crate::a::device_handle::DeviceHandle::Gpu;
use std::option::Option::None;
use std::sync::Arc;

pub(crate) fn shared_with(registry: ModelRegistry) -> GpuShared {
    GpuShared {
        kernels: Arc::new(
            KernelRegister::new(
                Gpu(0),
                Arc::new(StubCompilerFixture),
                Arc::new(StubLoaderFixture),
                library_kernel_source(),
            ),
        ),
        registry: Arc::new(registry),
        registrations: Arc::new(QueueRegistrations::new()),
        resolver: Arc::new(ScopeResolverRegistry::with_defaults()),
        cell_selector: None,
    }
}
