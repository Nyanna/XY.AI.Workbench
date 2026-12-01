use crate::a::stamp::Stamp;
use crate::a::stamp_counter::StampCounter;
use crate::a::stamp_error::StampError;
use std::default::Default;
use std::option::Option::Some;

#[test]
fn max_matches_last_issued() {
    let c = StampCounter::default();
    let s = c.next().unwrap();
    assert_eq!(c.max(), Some(s));
}
