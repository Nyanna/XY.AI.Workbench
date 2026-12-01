use crate::d::segment_arena_error::SegmentArenaError;
use std::string::ToString;

#[test]
fn error_displaySegment() {
    assert_eq!(SegmentArenaError::StaleRegion.to_string(), "stale Region");
    assert_eq!(SegmentArenaError::NoReplacement.to_string(), "kein Replacement");
    assert!(
        SegmentArenaError::Exhausted { requested : 1, available : 2 } .to_string()
        .starts_with("Arena erschöpft")
    );
}
