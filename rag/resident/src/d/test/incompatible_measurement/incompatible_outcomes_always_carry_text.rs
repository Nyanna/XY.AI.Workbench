use crate::c::deviation_outcome::DeviationOutcome;
use crate::b::validity::Validity;
use crate::a::validity_kind::ValidityKind;
use crate::d::incompatible_measurement::incompatibleMeasurement;
use std::string::String;
use std::string::ToString;

#[test]
fn incompatible_outcomes_always_carry_text() {
    for text in ["why".to_string(), String::new()] {
        match incompatibleMeasurement(text) {
            DeviationOutcome::Incompatible { validity } => {
                assert_eq!(validity.kind, ValidityKind::Degenerate);
                assert!(! validity.text.is_empty());
            }
            other => panic!("unexpected {other:?}"),
        }
    }
}
