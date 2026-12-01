use crate::a::device_handle::DeviceHandle;
use crate::a::resource_kind::ResourceKind;
use crate::a::state_load::StateLoad;
use std::sync::Mutex;

/// Tracks capacity and an exponentially smoothed throughput.
#[derive(Debug)]
pub(crate) struct LoadMeter {
    pub(crate) kind: ResourceKind,
    pub(crate) device: DeviceHandle,
    pub(crate) alpha: f64,
    pub(crate) state: Mutex<StateLoad>,
}
