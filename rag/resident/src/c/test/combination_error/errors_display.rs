use crate::b::axis_capability::AxisCapability;
use crate::c::combination_error::CombinationError;
use crate::a::name::Name;
use std::convert::Into;
use std::iter::Iterator;
use std::string::ToString;
use crate::c::combination_error::CombinationError::DuplicateAxis;
use crate::c::combination_error::CombinationError::InvalidName;
use crate::c::combination_error::CombinationError::NotSingleValued;
use crate::c::combination_error::CombinationError::Parse;

#[test]
fn errors_display() {
    let texts = [
        InvalidName("a,b".into()).to_string(),
        DuplicateAxis(AxisCapability::new("a")).to_string(),
        NotSingleValued { axis: AxisCapability::new("a"), count: 2 }.to_string(),
        Parse("x".into()).to_string(),
    ];
    assert!(texts.iter().all(|t| !t.is_empty()));
}
