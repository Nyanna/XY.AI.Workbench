use crate::c::capability_set::CapabilitySet;
use crate::a::device_handle::DeviceHandle;
use crate::a::index_id::IndexId;
use crate::e::lane::Lane;
use crate::a::lane_kind::LaneKind;
use crate::a::model_id::ModelId;
use crate::a::queue_kind::QueueKind;
use crate::a::resource_kind::ResourceKind;
use crate::f::shared_lane::SharedLane;
use std::clone::Clone;
use std::option::Option;
use std::string::String;
use std::vec::Vec;

/// One resource made visible to workers.
#[derive(Clone)]
pub(crate) struct Registration {
    pub(crate) subengine: String,
    pub(crate) queue: QueueKind,
    pub(crate) kind: ResourceKind,
    pub(crate) model: Option<ModelId>,
    pub(crate) index: Option<IndexId>,
    /// Set the registration was checked against.
    pub(crate) capabilities: CapabilitySet,
    pub(crate) device: DeviceHandle,
    pub(crate) lanes: Vec<(LaneKind, SharedLane)>,
}

#[cfg(test)]
#[path = "test/registration.rs"]
mod tests;
