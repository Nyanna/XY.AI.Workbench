use crate::a::stamp::Stamp;
use crate::a::stamp_counter::StampCounter;
use crate::a::stamp_error::StampError;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn resume_empty_behaves_like_new() {
    for c in [StampCounter::resume(None, None), StampCounter::resume(Some(0), Some(0))] {
        assert_eq!(c.max_raw(), None);
        assert_eq!(c.next().unwrap(), Stamp(1));
    }
}
