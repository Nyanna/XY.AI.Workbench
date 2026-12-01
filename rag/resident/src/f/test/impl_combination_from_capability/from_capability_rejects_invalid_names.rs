use crate::c::capability_set::CapabilitySet;
use crate::c::combination::Combination;
use crate::c::combination_error::CombinationError;
use std::result::Result::Err;

#[test]
fn from_capability_rejects_invalid_names() {
    let set = CapabilitySet::new().with("a,b", "v");
    assert!(matches!(
        Combination::from_capability(&set),
        Err(CombinationError::InvalidName(_))
    ));
}
