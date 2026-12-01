use crate::b::axis_capability::AxisCapability;
use crate::c::combination_error::CombinationError;
use crate::a::name::Name;
use std::convert::Into;
use std::iter::Iterator;
use std::string::ToString;

#[test]
fn errors_display() {
    let texts = [
        CombinationError::InvalidName("a,b".into()).to_string(),
        CombinationError::DuplicateAxis(AxisCapability::new("a")).to_string(),
        CombinationError::NotSingleValued { axis: AxisCapability::new("a"), count: 2 }.to_string(),
        CombinationError::Parse("x".into()).to_string(),
    ];
    assert!(texts.iter().all(|t| !t.is_empty()));
}
