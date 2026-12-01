use crate::b::axis_capability::AxisCapability;
use crate::a::dispersion::Dispersion;
use crate::a::estimator::Estimator;
use crate::a::name::Name;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::option::Option;
use std::time::Duration;
use std::vec::Vec;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct CalibrationConfig {
    pub(crate) max_deviation: f64,
    pub(crate) min_repeats: usize,
    pub(crate) time_window: Duration,
    pub(crate) stability_threshold: f64,
    pub(crate) chunk_budget: Duration,
    pub(crate) backoff: Duration,
    pub(crate) dispersion: Dispersion,
    pub(crate) estimator: Estimator,
    pub(crate) max_attempts: usize,
    pub(crate) max_duration: Option<Duration>,
    pub(crate) total_budget: Option<Duration>,
    pub(crate) dominance_margin: f64,
    pub(crate) separable_axes: Vec<AxisCapability>,
    pub(crate) full_product: bool,
    pub(crate) seq_start: usize,
    pub(crate) seq_factor: usize,
}
