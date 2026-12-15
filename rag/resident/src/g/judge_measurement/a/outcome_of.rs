use crate::c::assessment::Assessment;
use crate::c::deviation_outcome::DeviationOutcome;
use crate::b::validity::Validity;
use crate::a::validity_kind::ValidityKind;
use std::option::Option::Some;
use crate::a::validity_kind::ValidityKind::Valid;
use crate::c::deviation_outcome::DeviationOutcome::Incompatible;
use crate::c::deviation_outcome::DeviationOutcome::Measured;

pub(crate) fn outcome_of(assessment: Assessment) -> DeviationOutcome {
    match (assessment.validity.kind, assessment.worst_deviation) {
        (Valid, Some(deviation)) => {
            Measured {
                deviation,
                validity: assessment.validity,
            }
        }
        _ => {
            Incompatible {
                validity: assessment.validity,
            }
        }
    }
}
