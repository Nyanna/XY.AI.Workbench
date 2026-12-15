use crate::a::device_handle::DeviceHandle;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::g::gpu_lane_factory::GpuLaneFactory;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::f::lane_factory::LaneFactory;
use crate::a::lane_kind::LaneKind;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mock_backend_fixture::MockBackendFixture;
use std::clone::Clone;
use std::sync::Arc;
use crate::a::device_handle::DeviceHandle::GpuHandle;
use crate::a::lane_kind::LaneKind::Query;
use std::sync::atomic::Ordering::SeqCst;

#[test]
fn lane_factory_reports_stream_errors() {
    let backend = MockBackendFixture::single();
    backend.streams_before_failure.store(0, SeqCst);
    let factory = GpuLaneFactory::new(Arc::clone(&backend) as Arc<dyn GpuBackendBackend>, 0);
    let cfg = LaneConfig::preset(Query, GpuHandle(0));
    assert!(factory.create(&cfg).is_err());
}
