use crate::c::deviation_outcome::DeviationOutcome;
use crate::b::validity::Validity;
use crate::a::validity_kind::ValidityKind;
use std::string::ToString;

pub(crate) fn incompatibleResult() -> DeviationOutcome {
    DeviationOutcome::Incompatible {
        validity: Validity {
            kind: ValidityKind::ExceedsMax,
            text: "too far".to_string(),
        },
    }
}
