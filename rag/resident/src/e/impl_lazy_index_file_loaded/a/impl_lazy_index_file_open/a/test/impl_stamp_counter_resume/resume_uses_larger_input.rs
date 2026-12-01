use crate::a::stamp::Stamp;
use crate::a::stamp_counter::StampCounter;
use crate::a::stamp_error::StampError;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn resume_uses_larger_input() {
    let c = StampCounter::resume(Some(5), Some(9));
    assert_eq!(c.max_raw(), Some(9));
    assert_eq!(c.next().unwrap(), Stamp(10));
    let c = StampCounter::resume(Some(9), Some(5));
    assert_eq!(c.next().unwrap(), Stamp(10));
    let c = StampCounter::resume(Some(4), None);
    assert_eq!(c.next().unwrap(), Stamp(5));
}
