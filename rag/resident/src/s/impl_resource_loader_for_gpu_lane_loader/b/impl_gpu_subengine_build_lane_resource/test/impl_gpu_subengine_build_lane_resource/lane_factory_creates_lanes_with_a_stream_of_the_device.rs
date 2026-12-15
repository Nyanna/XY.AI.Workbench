use crate::a::device_handle::DeviceHandle;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::g::gpu_lane_factory::GpuLaneFactory;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::f::lane_factory::LaneFactory;
use crate::a::lane_kind::LaneKind;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mock_backend_fixture::MockBackendFixture;
use crate::a::priority::Priority;
use crate::a::lock::lock;
use std::clone::Clone;
use std::sync::Arc;
use crate::a::device_handle::DeviceHandle::GpuHandle;
use crate::a::lane_kind::LaneKind::CopyH2D;
use crate::a::lane_kind::LaneKind::Insert;
use crate::a::lane_kind::LaneKind::Query;

#[test]
fn lane_factory_creates_lanes_with_a_stream_of_the_device() {
    let backend = MockBackendFixture::single();
    let factory = GpuLaneFactory::new(Arc::clone(&backend) as Arc<dyn GpuBackendBackend>, 0);
    for kind in [Query, Insert, CopyH2D] {
        let cfg = LaneConfig::preset(kind, GpuHandle(0));
        let lane = factory.create(&cfg).unwrap();
        assert_eq!(lane.kind(), kind);
        assert_eq!(lane.device(), DeviceHandle::GpuHandle(0));
        assert!(lane.stream().is_some());
    }
    let streams = lock(&backend.streams).clone();
    assert_eq!(
        streams,
        vec![(0, Priority::High), (0, Priority::Normal), (0, Priority::Normal)]
    );
}
