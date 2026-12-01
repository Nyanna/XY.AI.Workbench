use crate::b::axis_capability::AxisCapability;
use crate::c::capability_set::CapabilitySet;
use crate::a::name::Name;
use crate::b::value_capability::ValueCapability;

impl CapabilitySet {
    pub(crate) fn contains(&self, axis: &AxisCapability, value: &ValueCapability) -> bool {
        self.0.get(axis).is_some_and(|v| v.contains(value))
    }
}
