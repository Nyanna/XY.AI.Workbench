use crate::e::cuda_backend::CudaBackend;
use crate::e::gpu_config::GpuConfig;
use crate::q::gpu_device_manager::GpuDeviceManager;
use crate::f::gpu_device_manager_config::GpuDeviceManagerConfig;
use crate::f::gpu_error::GpuError;
use crate::i::gpu_shared::GpuShared;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::as_dyn::as_dyn;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::config_fixture::configFixture;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::real::real;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::shared::shared;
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
