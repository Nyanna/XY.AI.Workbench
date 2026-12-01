use crate::b::axis_capability::AxisCapability;
use crate::c::capability_set::CapabilitySet;
use crate::b::value_capability::ValueCapability;
use std::iter::Extend;
use std::iter::FromIterator;
use std::iter::IntoIterator;

impl FromIterator<(AxisCapability, ValueCapability)> for CapabilitySet {
    fn from_iter<I: IntoIterator<Item = (AxisCapability, ValueCapability)>>(iter: I) -> Self {
        let mut set = CapabilitySet::new();
        set.extend(iter);
        set
    }
}
