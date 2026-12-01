use crate::b::axis_capability::AxisCapability;
use crate::c::capability_set::CapabilitySet;
use crate::a::name::Name;
use crate::b::value_capability::ValueCapability;
use std::collections::BTreeSet;
use std::option::Option;

impl CapabilitySet {
    pub(crate) fn values(&self, axis: &AxisCapability) -> Option<&BTreeSet<ValueCapability>> {
        self.0.get(axis)
    }
}

#[cfg(test)]
#[path = "test/impl_capability_set_values.rs"]
mod tests;
