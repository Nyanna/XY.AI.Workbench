use crate::e::cuda_backend::CudaBackend;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::b::gpu_device_info::GpuDeviceInfo;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::c::lane_error::LaneError;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::retained::retained;
use crate::a::device_handle::DeviceHandle::Gpu;
use crate::a::lane_kind::LaneKind::Query;
use crate::a::priority::Priority::High;
use crate::a::priority::Priority::Low;
use crate::a::priority::Priority::Normal;
use std::option::Option::Some;

#[test]
fn streams_record_events_that_complete() {
    let (backend, _) = retained();
    for priority in [High, Normal, Low] {
        let stream = backend.create_stream(0, priority).unwrap();
        let lane = Lane::new(
            LaneConfig::preset(Query, Gpu(0)),
            Some(stream),
        );
        let event = lane.record_event().unwrap();
        event.wait().unwrap();
        assert!(event.is_complete().unwrap());
        assert_eq!(event.device(), Gpu(0));
    }
}
