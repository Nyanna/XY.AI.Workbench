use crate::b::axis_capability::AxisCapability;
use crate::c::capability_set::CapabilitySet;
use crate::a::name::Name;
use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn nums(caps: &CapabilitySet, axis: &AxisCapability) -> Vec<u64> {
    caps.values(axis)
        .map(|vs| vs.iter().map(|v| v.as_str().parse().unwrap()).collect())
        .unwrap_or_default()
}
