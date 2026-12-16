use crate::a::detect_error::DetectError;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::e::gpu_config::GpuConfig;
use crate::b::gpu_device_info::GpuDeviceInfo;
use crate::f::gpu_error::GpuError;
use crate::i::gpu_shared::GpuShared;
use crate::p::gpu_subengine::GpuSubengine;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::mock_backend_fixture::MockBackendFixture;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::config_fixture::configFixture;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::device_fixture::deviceFixture;
use crate::a::lock::lock;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::shared::shared;
use std::clone::Clone;
use std::sync::Arc;

#[test]
fn new_reports_a_failed_capability_detection() {
    let backend = MockBackendFixture::single();
    lock(&backend.no_context).insert(0);
    let err = GpuSubengine::new(
        deviceFixture(0),
        Arc::clone(&backend) as Arc<dyn GpuBackendBackend>,
        shared(),
        configFixture(),
        )
        .err()
        .unwrap();
    assert!(
        matches!(err, GpuError::Capability(DetectError::NoDeviceContext)), "{err:?}"
    );
}
