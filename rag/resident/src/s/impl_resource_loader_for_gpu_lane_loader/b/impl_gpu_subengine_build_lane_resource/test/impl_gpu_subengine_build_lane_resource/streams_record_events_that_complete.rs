use crate::e::cuda_backend::CudaBackend;
use crate::a::device_handle::DeviceHandle;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::b::gpu_device_info::GpuDeviceInfo;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::c::lane_error::LaneError;
use crate::a::lane_kind::LaneKind;
use crate::a::priority::Priority;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::retained::retained;
use std::option::Option::Some;
use crate::a::device_handle::DeviceHandle::GpuHandle;
use crate::a::lane_kind::LaneKind::Query;
use crate::a::priority::Priority::High;
use crate::a::priority::Priority::Low;
use crate::a::priority::Priority::Normal;

#[test]
fn streams_record_events_that_complete() {
    let (backend, _) = retained();
    for priority in [High, Normal, Low] {
        let stream = backend.create_stream(0, priority).unwrap();
        let lane = Lane::new(
            LaneConfig::preset(Query, GpuHandle(0)),
            Some(stream),
        );
        let event = lane.record_event().unwrap();
        event.wait().unwrap();
        assert!(event.is_complete().unwrap());
        assert_eq!(event.device(), DeviceHandle::GpuHandle(0));
    }
}
