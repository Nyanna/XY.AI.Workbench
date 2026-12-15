use crate::a::arena_kind::ArenaKind;
use crate::a::generation::Generation;
use crate::b::region_error::RegionError;
use crate::b::region_handle::RegionHandle;
use std::result::Result::Err;
use crate::a::arena_kind::ArenaKind::Weights;

#[test]
fn new_overflow_and_empty() {
    let g = Generation::INITIAL;
    assert_eq!(
        RegionHandle::new(ArenaKind::Weights, u64::MAX, 1, g),
        Err(RegionError::Overflow)
    );
    let h = RegionHandle::new(Weights, 10, 0, g).unwrap();
    assert!(h.is_empty());
    assert_eq!(h.end(), 10);
    let h = RegionHandle::new(Weights, u64::MAX, 0, g).unwrap();
    assert_eq!(h.end(), u64::MAX);
}
