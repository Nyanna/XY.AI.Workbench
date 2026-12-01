use crate::f::impl_measurement_result_from_samples::a::stability::Stability;
use crate::b::validity::Validity;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::option::Option;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct MeasurementResult {
    pub(crate) robust_time_ns: f64,
    /// `None` when the combination is incompatible.
    pub(crate) deviation: Option<f64>,
    pub(crate) validity: Validity,
    pub(crate) stability: Stability,
    pub(crate) samples: usize,
    pub(crate) rel_uncertainty: f64,
}

#[cfg(test)]
#[path = "test/measurement_result.rs"]
mod tests;
