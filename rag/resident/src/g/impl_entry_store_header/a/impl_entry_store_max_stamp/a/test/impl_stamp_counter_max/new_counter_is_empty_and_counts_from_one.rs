use crate::a::stamp::Stamp;
use crate::a::stamp_counter::StampCounter;
use crate::a::stamp_error::StampError;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn new_counter_is_empty_and_counts_from_one() {
    let c = StampCounter::new();
    assert_eq!(c.max(), None);
    assert_eq!(c.max_raw(), None);
    assert_eq!(c.next().unwrap(), Stamp(1));
    assert_eq!(c.next().unwrap(), Stamp(2));
    assert_eq!(c.max_raw(), Some(2));
}
