use crate::b::axis_capability::AxisCapability;
use crate::c::combination::Combination;
use crate::a::name::Name;
use crate::b::value_capability::ValueCapability;
use std::option::Option;

impl Combination {
    pub(crate) fn value(&self, axis: &AxisCapability) -> Option<&ValueCapability> {
        self.values.get(axis)
    }
}
