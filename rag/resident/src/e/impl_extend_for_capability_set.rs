use crate::b::axis_capability::AxisCapability;
use crate::c::capability_set::CapabilitySet;
use crate::a::name::Name;
use crate::b::value_capability::ValueCapability;
use std::iter::Extend;
use std::iter::IntoIterator;

impl Extend<(AxisCapability, ValueCapability)> for CapabilitySet {
    fn extend<I: IntoIterator<Item = (AxisCapability, ValueCapability)>>(&mut self, iter: I) {
        for (a, v) in iter {
            self.add(a, v);
        }
    }
}
