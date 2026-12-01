use crate::c::capability_set::CapabilitySet;
use crate::b::idle_notification::IdleNotification;
use crate::c::model_descriptor::ModelDescriptor;
use crate::d::model_descriptors::ModelDescriptors;
use crate::a::resource_kind::ResourceKind;
use std::string::String;
use std::vec::Vec;

/// Everything kept together for one expansion.
pub(crate) struct ExpansionContext<'a> {
    pub(crate) model: &'a ModelDescriptor,
    pub(crate) models: &'a ModelDescriptors,
    pub(crate) capabilities: &'a CapabilitySet,
    pub(crate) offers: &'a [(String, Vec<ResourceKind>)],
    pub(crate) idle: &'a IdleNotification,
}
