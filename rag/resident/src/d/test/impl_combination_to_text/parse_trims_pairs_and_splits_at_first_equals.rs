use crate::c::combination::Combination;
use crate::c::combination_error::CombinationError;
use std::result::Result::Err;
use std::string::ToString;

#[test]
fn parse_trims_pairs_and_splits_at_first_equals() {
    let c: Combination = "  a=1 ,\tb=2  ".parse().unwrap();
    assert_eq!(c.to_text(), "a=1, b=2");
    assert_eq!(
        "a=b=c".parse::<Combination>(),
        Err(CombinationError::InvalidName("b=c".to_string()))
    );
}
