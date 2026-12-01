use crate::c::capability_set::CapabilitySet;
use crate::a::queue_kind::QueueKind;
use crate::a::resource_kind::ResourceKind;
use std::default::Default;
use std::vec::Vec;

#[derive(Default)]
pub(crate) struct EngineState {
    pub(crate) capabilities: Vec<(QueueKind, CapabilitySet)>,
    pub(crate) offers: Vec<ResourceKind>,
}
