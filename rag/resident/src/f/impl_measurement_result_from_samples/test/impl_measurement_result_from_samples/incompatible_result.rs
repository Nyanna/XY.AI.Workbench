use crate::c::deviation_outcome::DeviationOutcome;
use crate::b::validity::Validity;
use crate::a::validity_kind::ValidityKind;
use std::string::ToString;
use crate::a::validity_kind::ValidityKind::ExceedsMax;
use crate::c::deviation_outcome::DeviationOutcome::Incompatible;

pub(crate) fn incompatibleResult() -> DeviationOutcome {
    Incompatible {
        validity: Validity {
            kind: ExceedsMax,
            text: "too far".to_string(),
        },
    }
}
