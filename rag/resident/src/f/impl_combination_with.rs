use crate::b::axis_capability::AxisCapability;
use crate::c::combination::Combination;
use crate::c::combination_error::CombinationError;
use crate::b::value_capability::ValueCapability;
use std::convert::Into;
use std::result::Result::Ok;
use std::result::Result;

impl Combination {
    pub(crate) fn with(
        mut self,
        axis: impl Into<AxisCapability>,
        value: impl Into<ValueCapability>,
    ) -> Result<Self, CombinationError> {
        self.set(axis, value)?;
        Ok(self)
    }
}

#[cfg(test)]
#[path = "test/impl_combination_with.rs"]
mod tests;
