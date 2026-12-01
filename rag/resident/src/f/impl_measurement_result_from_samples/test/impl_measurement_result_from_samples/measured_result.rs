use crate::c::deviation_outcome::DeviationOutcome;
use crate::b::validity::Validity;
#[cfg(test)]
use crate::f::impl_measurement_result_from_samples::impl_measurement_result_from_samples::tests::valid::valid;

pub(crate) fn measuredResult(d: f64) -> DeviationOutcome {
    DeviationOutcome::Measured {
        deviation: d,
        validity: valid(),
    }
}
