use crate::c::capability_set::CapabilitySet;
use crate::c::combination::Combination;
use crate::a::name::Name;
use std::clone::Clone;

impl Combination {
    pub(crate) fn to_capability(&self) -> CapabilitySet {
        let mut set = CapabilitySet::new();
        for (axis, value) in &self.values {
            set.add(axis.clone(), value.clone());
        }
        set
    }
}
