use crate::e::cuda_backend::CudaBackend;
use crate::e::gpu_config::GpuConfig;
use crate::q::gpu_device_manager::GpuDeviceManager;
use crate::f::gpu_device_manager_config::GpuDeviceManagerConfig;
use crate::f::gpu_error::GpuError;
use crate::i::gpu_shared::GpuShared;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::as_dyn::as_dyn;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::config_fixture::configFixture;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::real::real;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::shared::shared;
use std::option::Option::None;
use std::sync::Arc;

pub(crate) fn real_manager() -> (Arc<CudaBackend>, GpuDeviceManager) {
    let backend = real();
    let manager = GpuDeviceManager::new(
            as_dyn(&backend),
            shared(),
            GpuDeviceManagerConfig {
                devices: None,
                gpu: configFixture(),
            },
        )
        .unwrap();
    (backend, manager)
}
