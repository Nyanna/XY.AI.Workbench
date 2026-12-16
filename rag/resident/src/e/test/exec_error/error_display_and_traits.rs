use crate::e::exec_error::ExecError;
use crate::e::exec_error::ExecError::Progress;
use crate::d::segment_arena_error::SegmentArenaError::Exhausted;
use std::clone::Clone;
use std::error::Error;
use std::string::ToString;

#[test]
fn error_display_and_traits() {
    assert_eq!(
        ExecError::ArenaExhausted { max_ranges : 3 } .to_string(), "Arena erschöpft"
    );
    let exhausted = Exhausted {
        requested: 1,
        available: 0,
    };
    assert_eq!(ExecError::Arena(exhausted.clone()).to_string(), exhausted.to_string());
    assert!(! ExecError::InvalidConfig.to_string().is_empty());
    let e: &dyn Error = &Progress("x".to_string());
    assert!(e.to_string().contains('x'));
}
