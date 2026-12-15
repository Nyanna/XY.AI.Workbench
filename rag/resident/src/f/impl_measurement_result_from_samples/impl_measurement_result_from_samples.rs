use crate::c::deviation_outcome::DeviationOutcome;
use crate::e::measure_error::MeasureError;
use crate::f::impl_measurement_result_from_samples::b::measurement_result::MeasurementResult;
use crate::f::impl_measurement_result_from_samples::a::stable_max_spread::STABLE_MAX_SPREAD;
use crate::f::impl_measurement_result_from_samples::a::stability::Stability;
use crate::b::validity::Validity;
use std::clone::Clone;
use std::iter::Iterator;
use std::ops::Sub;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;
use crate::c::deviation_outcome::DeviationOutcome::Incompatible;
use crate::c::deviation_outcome::DeviationOutcome::Measured;
use crate::e::measure_error::MeasureError::NoSamples;
use crate::f::impl_measurement_result_from_samples::a::stability::Stability::Stable;
use crate::f::impl_measurement_result_from_samples::a::stability::Stability::Unstable;

impl MeasurementResult {
    pub(crate) fn from_samples(
        samples: &[f64],
        deviation: &DeviationOutcome,
    ) -> Result<Self, MeasureError> {
        if samples.is_empty() || samples.iter().any(|s| !s.is_finite() || *s < 0.0) {
            return Err(NoSamples);
        }
        let n = samples.len();
        let median = median_of_sortedResult(&sorted_copy(samples));
        let spread = if n < 2 {
            0.0
        } else {
            let deviations: Vec<f64> = samples
                .iter()
                .map(|s| (s - median).abs())
                .collect();
            let mad = median_of_sortedResult(&sorted_copy(&deviations));
            if median > 0.0 { MAD_SCALE * mad / median } else { 0.0 }
        };
        let rel_uncertainty = if n >= 2 {
            spread / (n as f64).sqrt()
        } else {
            f64::INFINITY
        };
        let stability = if n >= 2 && spread <= STABLE_MAX_SPREAD {
            Stable
        } else {
            Unstable
        };
        let (deviation, validity) = match deviation {
            Measured { deviation, validity } => {
                (Some(*deviation), validity.clone())
            }
            Incompatible { validity } => (None, validity.clone()),
        };
        Ok(MeasurementResult {
            robust_time_ns: median,
            deviation,
            validity,
            stability,
            samples: n,
            rel_uncertainty,
        })
    }
}

pub(crate) const MAD_SCALE: f64 = 1.4826;

pub(crate) fn median_of_sortedResult(sorted: &[f64]) -> f64 {
    let n = sorted.len();
    if n == 0 {
        return 0.0;
    }
    if n % 2 == 1 { sorted[n / 2] } else { (sorted[n / 2 - 1] + sorted[n / 2]) / 2.0 }
}

pub(crate) fn sorted_copy(values: &[f64]) -> Vec<f64> {
    let mut v = values.to_vec();
    v.sort_by(|a, b| a.total_cmp(b));
    v
}

#[cfg(test)]
#[path = "test/impl_measurement_result_from_samples.rs"]
mod tests;
