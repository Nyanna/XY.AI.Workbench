use crate::c::combination::Combination;
use crate::c::combination_error::CombinationError;
use std::iter::Iterator;
use std::result::Result::Err;
use std::string::ToString;

#[test]
fn invalid_names_are_rejectedInvalid() {
    for bad in ["", "a,b", "a=b", " a", "a "] {
        let mut c = Combination::new();
        assert_eq!(c.set(bad, "v"), Err(CombinationError::InvalidName(bad.to_string())));
        assert_eq!(c.set("a", bad), Err(CombinationError::InvalidName(bad.to_string())));
        assert_eq!(c.iter().count(), 0);
    }
    assert!(Combination::new().set("a b", "c d").is_ok());
}
