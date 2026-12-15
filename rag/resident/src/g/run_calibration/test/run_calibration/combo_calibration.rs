use crate::b::axis_capability::AxisCapability;
use crate::c::combination::Combination;
use crate::c::combination_error::CombinationError;
use crate::a::name::Name;
use crate::b::value_capability::ValueCapability;
use std::iter::Iterator;

pub(crate) fn comboCalibration(pairs: &[(&str, &str)]) -> Combination {
    Combination::from_values(
        pairs.iter().map(|(a, v)| (AxisCapability::new(a), ValueCapability::new(v))).collect(),
        )
        .unwrap()
}
