use crate::b::axis_capability::AxisCapability;
use crate::c::capability_set::CapabilitySet;
use crate::a::name::Name;
use crate::b::value_capability::ValueCapability;

pub(crate) fn has(caps: &CapabilitySet, axis: AxisCapability, value: ValueCapability) -> bool {
    caps.contains(&axis, &value)
}
