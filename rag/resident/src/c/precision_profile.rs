use crate::b::axis_capability::AxisCapability;
use crate::a::name::Name;
use crate::b::value_capability::ValueCapability;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::collections::BTreeMap;

/// Unnamed precision profile; position 0 is fastest, 1 most precise.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PrecisionProfile {
    pub(crate) position: f64,
    pub(crate) config: BTreeMap<AxisCapability, ValueCapability>,
}
