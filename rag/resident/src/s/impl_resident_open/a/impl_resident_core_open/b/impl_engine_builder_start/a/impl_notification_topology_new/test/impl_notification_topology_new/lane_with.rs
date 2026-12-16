use crate::a::device_handle::DeviceHandle::Cpu;
use crate::a::lane_kind::LaneKind::Query;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::b::stream_backend::StreamBackend;
use std::boxed::Box;
use std::option::Option::Some;

pub(crate) fn lane_with(stream: impl StreamBackend + 'static) -> Lane {
    Lane::new(
        LaneConfig::preset(Query, Cpu),
        Some(Box::new(stream)),
    )
}
