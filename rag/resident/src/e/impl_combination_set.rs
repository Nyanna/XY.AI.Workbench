use crate::b::axis_capability::AxisCapability;
use crate::c::combination::Combination;
use crate::c::combination_error::CombinationError;
use crate::a::name::Name;
use crate::b::value_capability::ValueCapability;
use crate::d::check_name::check_name;
use std::convert::Into;
use std::result::Result::Ok;
use std::result::Result;

impl Combination {
    /// Replaces an existing value of the axis.
    pub(crate) fn set(
        &mut self,
        axis: impl Into<AxisCapability>,
        value: impl Into<ValueCapability>,
    ) -> Result<(), CombinationError> {
        let axis = axis.into();
        let value = value.into();
        check_name(axis.as_str())?;
        check_name(value.as_str())?;
        self.values.insert(axis, value);
        Ok(())
    }
}
