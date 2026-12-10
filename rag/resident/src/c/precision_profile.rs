use crate::b::axis_capability::AxisCapability;
use crate::a::name::Name;
use crate::a::precision::Precision;
use crate::b::value_capability::ValueCapability;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::collections::BTreeMap;

/// Unnamed precision profile on the calibrated scale between fastest and most precise.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PrecisionProfile {
    pub(crate) position: Precision,
    pub(crate) config: BTreeMap<AxisCapability, ValueCapability>,
}
