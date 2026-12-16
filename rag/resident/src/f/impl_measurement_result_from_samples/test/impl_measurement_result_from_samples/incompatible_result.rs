use crate::a::validity_kind::ValidityKind::ExceedsMax;
use crate::c::deviation_outcome::DeviationOutcome::Incompatible;
use crate::c::deviation_outcome::DeviationOutcome;
use crate::b::validity::Validity;
use std::string::ToString;

pub(crate) fn incompatibleResult() -> DeviationOutcome {
    Incompatible {
        validity: Validity {
            kind: ExceedsMax,
            text: "too far".to_string(),
        },
    }
}
