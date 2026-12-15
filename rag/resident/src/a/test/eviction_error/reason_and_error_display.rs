use crate::a::evict_reason::EvictReason;
use crate::a::eviction_error::EvictionError;
use std::boxed::Box;
use std::string::ToString;
use crate::a::eviction_error::EvictionError::Exhausted;
use std::error::Error;

#[test]
fn reason_and_error_display() {
    assert_eq!(EvictReason::Idle.to_string(), "idle");
    assert_eq!(EvictReason::Pressure.to_string(), "pressure");
    assert_eq!(EvictReason::SpaceNeed.to_string(), "space-need");
    let err = Exhausted {
        requested: 5,
        available: 1,
    };
    assert_eq!(err.to_string(), "Arena erschöpft");
    let boxed: Box<dyn Error> = Box::new(err);
    assert_eq!(boxed.to_string(), "Arena erschöpft");
}
