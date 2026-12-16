use crate::c::deviation_outcome::DeviationOutcome;
use crate::b::validity::Validity;
use crate::c::deviation_outcome::DeviationOutcome::Incompatible;
use crate::a::validity_kind::ValidityKind::ExceedsMax;
use std::string::ToString;

pub(crate) fn incompatibleResult() -> DeviationOutcome {
    Incompatible {
        validity: Validity {
            kind: ExceedsMax,
            text: "too far".to_string(),
        },
    }
}
