use crate::a::stamp::Stamp;
use crate::a::stamp_counter::StampCounter;
use crate::a::stamp_error::StampError;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::string::ToString;

#[test]
fn exhaustion_is_stable() {
    let c = StampCounter::resume(Some(u64::MAX - 1), None);
    assert_eq!(c.next().unwrap(), Stamp(u64::MAX));
    assert_eq!(c.next(), Err(StampError::Exhausted));
    assert_eq!(c.next(), Err(StampError::Exhausted));
    assert_eq!(c.max_raw(), Some(u64::MAX));
    assert!(! StampError::Exhausted.to_string().is_empty());
}
