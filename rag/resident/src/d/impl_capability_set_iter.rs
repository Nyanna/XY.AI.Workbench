use crate::b::axis_capability::AxisCapability;
use crate::c::capability_set::CapabilitySet;
use crate::a::name::Name;
use crate::b::value_capability::ValueCapability;
use std::iter::Iterator;

impl CapabilitySet {
    pub(crate) fn iter(&self) -> impl Iterator<Item = (&AxisCapability, &ValueCapability)> {
        self.0.iter().flat_map(|(a, vs)| vs.iter().map(move |v| (a, v)))
    }
}
