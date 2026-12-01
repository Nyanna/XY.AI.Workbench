use crate::b::axis_capability::AxisCapability;
use crate::c::capability_set::CapabilitySet;
use crate::a::name::Name;
use crate::b::value_capability::ValueCapability;
use std::convert::Into;

impl CapabilitySet {
    /// Adds a value to an axis; returns true if newly inserted.
    pub(crate) fn add(&mut self, axis: impl Into<AxisCapability>, value: impl Into<ValueCapability>) -> bool {
        self.0.entry(axis.into()).or_default().insert(value.into())
    }
}
