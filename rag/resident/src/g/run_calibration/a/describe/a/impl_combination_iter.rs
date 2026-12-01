use crate::b::axis_capability::AxisCapability;
use crate::c::combination::Combination;
use crate::a::name::Name;
use crate::b::value_capability::ValueCapability;
use std::iter::Iterator;

impl Combination {
    /// Ascending by axis.
    pub(crate) fn iter(&self) -> impl Iterator<Item = (&AxisCapability, &ValueCapability)> {
        self.values.iter()
    }
}

#[cfg(test)]
#[path = "test/impl_combination_iter.rs"]
mod tests;
