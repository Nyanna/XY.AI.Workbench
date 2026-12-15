use crate::a::device_handle::DeviceHandle;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::a::lane_kind::LaneKind;
use crate::b::stream_backend::StreamBackend;
use std::boxed::Box;
use std::option::Option::Some;
use crate::a::device_handle::DeviceHandle::CpuHandle;
use crate::a::lane_kind::LaneKind::Query;

pub(crate) fn lane_with(stream: impl StreamBackend + 'static) -> Lane {
    Lane::new(
        LaneConfig::preset(Query, CpuHandle),
        Some(Box::new(stream)),
    )
}
