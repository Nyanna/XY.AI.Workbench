use crate::b::axis_capability::AxisCapability;
use crate::a::name::Name;
use crate::b::value_capability::ValueCapability;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::collections::BTreeMap;

/// One calibration measurement.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Measurement {
    pub(crate) config: BTreeMap<AxisCapability, ValueCapability>,
    pub(crate) time: f64,
    pub(crate) deviation: f64,
}

#[cfg(test)]
#[path = "test/measurement.rs"]
mod tests;
