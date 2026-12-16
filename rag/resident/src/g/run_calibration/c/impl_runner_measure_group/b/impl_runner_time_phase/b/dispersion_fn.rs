use crate::a::dispersion::Dispersion;
use crate::g::run_calibration::c::impl_runner_measure_group::b::impl_runner_time_phase::a::median_of_sorted_statistics::median_of_sortedStatistics;
use crate::g::run_calibration::c::impl_runner_measure_group::b::impl_runner_time_phase::a::sorted_valid::sorted_valid;
use crate::a::dispersion::Dispersion::CoefficientOfVariation;
use crate::a::dispersion::Dispersion::TrimmedRange;
use std::iter::Iterator;
use std::ops::Index;
use std::ops::Sub;

pub(crate) fn dispersion(samples: &[f64], kind: Dispersion) -> f64 {
    let v = sorted_valid(samples);
    let n = v.len();
    if n < MIN_DISPERSION_SAMPLES {
        return f64::INFINITY;
    }
    let (spread, center) = match kind {
        CoefficientOfVariation => {
            let mean = v.iter().sum::<f64>() / n as f64;
            let var = v.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / (n - 1) as f64;
            (var.sqrt(), mean)
        }
        TrimmedRange => {
            let kept = &v[..n - n / 5];
            (kept[kept.len() - 1] - kept[0], median_of_sortedStatistics(kept))
        }
    };
    if !(center > 0.0) {
        return f64::INFINITY;
    }
    let r = spread / center;
    if r.is_finite() {
        r
    } else {
        f64::INFINITY
    }
}

/// Minimum number of valid samples for `dispersion`.
pub(crate) const MIN_DISPERSION_SAMPLES: usize = 3;

#[cfg(test)]
#[path = "test/dispersion_fn.rs"]
mod tests;
