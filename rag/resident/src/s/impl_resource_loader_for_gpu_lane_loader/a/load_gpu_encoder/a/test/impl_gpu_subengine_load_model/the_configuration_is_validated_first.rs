use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::e::gpu_config::GpuConfig;
use crate::q::gpu_device_manager::GpuDeviceManager;
use crate::f::gpu_device_manager_config::GpuDeviceManagerConfig;
use crate::f::gpu_error::GpuError;
use crate::i::gpu_shared::GpuShared;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::mock_backend_fixture::MockBackendFixture;
use crate::a::lock::lock;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::manager_cfg::manager_cfg;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::shared::shared;
use std::clone::Clone;
use std::option::Option::None;
use std::sync::Arc;

#[test]
fn the_configuration_is_validated_first() {
    let backend = MockBackendFixture::single();
    let mut cfg = manager_cfg(None);
    cfg.gpu.worker_lanes = 0;
    let err = GpuDeviceManager::new(
        Arc::clone(&backend) as Arc<dyn GpuBackendBackend>,
        shared(),
        cfg,
        )
        .err()
        .unwrap();
    assert!(matches!(err, GpuError::InvalidConfig(_)), "{err:?}");
    assert!(lock(& backend.retained).is_empty());
}
