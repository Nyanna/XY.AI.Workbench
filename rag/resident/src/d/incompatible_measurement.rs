use crate::c::deviation_outcome::DeviationOutcome;
use crate::b::validity::Validity;
use crate::a::validity_kind::ValidityKind;
use std::string::String;
use std::string::ToString;

pub(crate) fn incompatibleMeasurement(text: String) -> DeviationOutcome {
    let text = if text.is_empty() {
        "combination cannot be processed".to_string()
    } else {
        text
    };
    DeviationOutcome::Incompatible {
        validity: Validity {
            kind: ValidityKind::Degenerate,
            text,
        },
    }
}

#[cfg(test)]
#[path = "test/incompatible_measurement.rs"]
mod tests;
