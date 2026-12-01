use crate::b::axis_capability::AxisCapability;
use crate::c::combination::Combination;
use crate::c::combination_error::CombinationError;
use crate::a::name::Name;
use std::result::Result::Err;

#[test]
fn parse_errors() {
    assert!(matches!("a".parse::<Combination>(), Err(CombinationError::Parse(_))));
    assert!(matches!("=1".parse::<Combination>(), Err(CombinationError::Parse(_))));
    assert!(matches!("a=".parse::<Combination>(), Err(CombinationError::Parse(_))));
    assert!(matches!("a=1,".parse::<Combination>(), Err(CombinationError::Parse(_))));
    assert_eq!(
        "a=1, a=2".parse::<Combination>(),
        Err(CombinationError::DuplicateAxis(AxisCapability::new("a")))
    );
}
