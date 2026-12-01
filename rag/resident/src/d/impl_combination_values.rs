use crate::b::axis_capability::AxisCapability;
use crate::c::combination::Combination;
use crate::a::name::Name;
use crate::b::value_capability::ValueCapability;
use std::collections::BTreeMap;

impl Combination {
    pub(crate) fn values(&self) -> &BTreeMap<AxisCapability, ValueCapability> {
        &self.values
    }
}
