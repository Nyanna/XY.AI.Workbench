use crate::b::axis_capability::AxisCapability;
use crate::c::capability_set::CapabilitySet;
use crate::a::name::Name;
use std::iter::Iterator;

impl CapabilitySet {
    pub(crate) fn axes(&self) -> impl Iterator<Item = &AxisCapability> {
        self.0.keys()
    }
}
