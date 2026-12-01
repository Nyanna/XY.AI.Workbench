use crate::c::assessment::Assessment;
use crate::c::deviation_outcome::DeviationOutcome;
use crate::b::validity::Validity;
use crate::a::validity_kind::ValidityKind;
use std::option::Option::Some;

pub(crate) fn outcome_of(assessment: Assessment) -> DeviationOutcome {
    match (assessment.validity.kind, assessment.worst_deviation) {
        (ValidityKind::Valid, Some(deviation)) => {
            DeviationOutcome::Measured {
                deviation,
                validity: assessment.validity,
            }
        }
        _ => {
            DeviationOutcome::Incompatible {
                validity: assessment.validity,
            }
        }
    }
}
