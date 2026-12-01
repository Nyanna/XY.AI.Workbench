use crate::b::axis_capability::AxisCapability;
use crate::c::capability_set::CapabilitySet;
use crate::e::resource_requirements::ResourceRequirements;
use crate::b::value_capability::ValueCapability;
use std::convert::Into;

impl ResourceRequirements {
    pub(crate) fn with_capability(mut self, axis: impl Into<AxisCapability>, value: impl Into<ValueCapability>) -> Self {
        self.capabilities.add(axis, value);
        self
    }
}
