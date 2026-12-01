use crate::c::capability_set::CapabilitySet;
use crate::a::device_handle::DeviceHandle;
use crate::b::lane_config::LaneConfig;
use crate::a::queue_kind::QueueKind;
use crate::a::resource_kind::ResourceKind;
use std::string::String;
use std::vec::Vec;

pub(crate) struct SubengineConfig {
    /// Unique within one planner.
    pub(crate) name: String,
    pub(crate) device: DeviceHandle,
    /// `Cpu` for `DeviceHandle::Cpu`, `Gpu` for `DeviceHandle::Gpu`.
    pub(crate) own_queue: QueueKind,
    pub(crate) own_capabilities: CapabilitySet,
    /// Reported for `Shared`; must be a subset of `own_capabilities`.
    pub(crate) shared_capabilities: CapabilitySet,
    pub(crate) offers: Vec<ResourceKind>,
    /// One lane per entry, all on `device`.
    pub(crate) lanes: Vec<LaneConfig>,
}
