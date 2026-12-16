use crate::c::deviation_outcome::DeviationOutcome;
use crate::e::measure_error::MeasureError;
use crate::b::validity::Validity;
use crate::h::impl_measure_backend_new::tests::validity_fn::validity;
use crate::c::deviation_outcome::DeviationOutcome::Measured;
use crate::a::validity_kind::ValidityKind::Valid;
use std::result::Result::Ok;
use std::result::Result;

pub(crate) fn no_deviation() -> Result<DeviationOutcome, MeasureError> {
    Ok(Measured {
        deviation: 0.0,
        validity: validity(Valid),
    })
}
