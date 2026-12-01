use crate::a::device_handle::DeviceHandle;
use crate::a::gap_kind::GapKind;
use crate::e::lane::Lane;
use std::time::Duration;
use std::time::Instant;

pub(crate) struct GapContext<'a> {
    pub(crate) lane: &'a Lane,
    pub(crate) device: &'a DeviceHandle,
    pub(crate) kind: GapKind,
    pub(crate) start: Instant,
    pub(crate) budget: Duration,
}
