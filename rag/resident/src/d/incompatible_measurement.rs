use crate::c::deviation_outcome::DeviationOutcome;
use crate::b::validity::Validity;
use crate::a::validity_kind::ValidityKind;
use std::string::String;
use std::string::ToString;
use crate::a::validity_kind::ValidityKind::Degenerate;
use crate::c::deviation_outcome::DeviationOutcome::Incompatible;

pub(crate) fn incompatibleMeasurement(text: String) -> DeviationOutcome {
    let text = if text.is_empty() {
        "combination cannot be processed".to_string()
    } else {
        text
    };
    Incompatible {
        validity: Validity {
            kind: Degenerate,
            text,
        },
    }
}

#[cfg(test)]
#[path = "test/incompatible_measurement.rs"]
mod tests;
