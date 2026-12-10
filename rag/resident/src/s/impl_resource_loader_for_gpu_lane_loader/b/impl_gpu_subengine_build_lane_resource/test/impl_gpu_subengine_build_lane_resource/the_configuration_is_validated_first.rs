use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::e::gpu_config::GpuConfig;
use crate::q::gpu_device_manager::GpuDeviceManager;
use crate::f::gpu_device_manager_config::GpuDeviceManagerConfig;
use crate::f::gpu_error::GpuError;
use crate::i::gpu_shared::GpuShared;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mock_backend_fixture::MockBackendFixture;
use crate::a::lock::lock;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::manager_cfg::manager_cfg;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::shared::shared;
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
