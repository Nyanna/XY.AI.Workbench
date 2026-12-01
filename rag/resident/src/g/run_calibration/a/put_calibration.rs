use crate::b::axis_capability::AxisCapability;
use crate::c::combination::Combination;
use crate::c::combination_error::CombinationError;
use crate::a::name::Name;
use crate::b::value_capability::ValueCapability;
use std::clone::Clone;

/// Sets a value on a combination whose names were validated before the run.
pub(crate) fn putCalibration(c: &mut Combination, axis: &AxisCapability, value: &ValueCapability) {
    let _ = c.set(axis.clone(), value.clone());
}
