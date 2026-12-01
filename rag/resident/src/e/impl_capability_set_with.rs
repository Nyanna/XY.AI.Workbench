use crate::b::axis_capability::AxisCapability;
use crate::c::capability_set::CapabilitySet;
use crate::b::value_capability::ValueCapability;
use std::convert::Into;

impl CapabilitySet {
    pub(crate) fn with(mut self, axis: impl Into<AxisCapability>, value: impl Into<ValueCapability>) -> Self {
        self.add(axis, value);
        self
    }
}

#[cfg(test)]
#[path = "test/impl_capability_set_with.rs"]
mod tests;
