use crate::c::combination::Combination;
use crate::c::deviation_outcome::DeviationOutcome;
use crate::e::measure_error::MeasureError;
use crate::a::time_probe::TimeProbe;
use std::marker::Send;
use std::marker::Sync;
use std::result::Result;

pub(crate) trait Measure: Send + Sync {
    /// Deviation against the reference; warms up on first use.
    fn deviation(&self, combo: &Combination) -> Result<DeviationOutcome, MeasureError>;
    /// One time probe scaled to the time window; warms up on first use.
    fn time_probe(&self, combo: &Combination) -> Result<TimeProbe, MeasureError>;
}
