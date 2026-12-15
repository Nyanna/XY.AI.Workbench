use crate::b::axis_capability::AxisCapability;
use crate::c::combination::Combination;
use crate::c::combination_error::CombinationError;
use crate::a::name::Name;
use crate::b::value_capability::ValueCapability;
use crate::d::check_name::check_name;
use std::collections::BTreeMap;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

impl Combination {
    /// Validates every name; `seq_lens` stays empty.
    pub(crate) fn from_values(values: BTreeMap<AxisCapability, ValueCapability>) -> Result<Self, CombinationError> {
        for (axis, value) in &values {
            check_name(axis.as_str())?;
            check_name(value.as_str())?;
        }
        Ok(Combination {
            values,
            seq_lens: Vec::new(),
        })
    }
}

#[cfg(test)]
#[path = "test/impl_combination_from_values.rs"]
mod tests;
