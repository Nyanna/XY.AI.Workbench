use crate::a::device_handle::DeviceHandle;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::f::impl_fmt_display_for_event::a::impl_event_device::tests::fake_stream_device::FakeStreamDevice;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::c::lane_error::LaneError;
use crate::a::lane_kind::LaneKind;
use std::boxed::Box;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;
use crate::a::device_handle::DeviceHandle::CpuHandle;
use crate::a::device_handle::DeviceHandle::GpuHandle;
use crate::a::lane_kind::LaneKind::CopyH2D;
use crate::a::lane_kind::LaneKind::Insert;
use crate::c::lane_error::LaneError::Record;

#[test]
fn lane_record_event() {
    let cpu_lane = Lane::new(
        LaneConfig::preset(Insert, CpuHandle),
        None,
    );
    assert_eq!(cpu_lane.record_event().unwrap_err(), LaneError::NoStreamBackend);
    assert!(cpu_lane.last_event().is_none());
    let cfg = LaneConfig::preset(CopyH2D, GpuHandle(2));
    let lane = Lane::new(cfg.clone(), Some(Box::new(FakeStreamDevice { fail: false })));
    let ev = lane.record_event().unwrap();
    assert_eq!(ev.device(), DeviceHandle::GpuHandle(2));
    assert!(lane.last_event().is_some());
    let bad = Lane::new(cfg, Some(Box::new(FakeStreamDevice { fail: true })));
    match bad.record_event().unwrap_err() {
        Record(e) => {
            assert_eq!(e.device, DeviceHandle::GpuHandle(2));
            assert_eq!(e.cause, "no record");
        }
        other => panic!("unexpected {other:?}"),
    }
}
