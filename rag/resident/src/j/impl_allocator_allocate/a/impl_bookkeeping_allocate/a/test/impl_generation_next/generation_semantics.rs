use crate::a::arena_kind::ArenaKind;
use crate::a::generation::Generation;
use crate::b::region_error::RegionError;
use crate::b::region_handle::RegionHandle;
use std::default::Default;
use std::option::Option::None;
use std::option::Option::Some;
use crate::a::arena_kind::ArenaKind::Weights;

#[test]
fn generation_semantics() {
    assert_eq!(Generation::default(), Generation::INITIAL);
    assert_eq!(Generation(1).next(), Some(Generation(2)));
    assert_eq!(Generation(u64::MAX).next(), None);
    let h = RegionHandle::new(Weights, 1, 2, Generation(5)).unwrap();
    assert!(h.is_current(Generation(5)));
    assert!(!h.is_current(Generation(4)));
    assert!(!h.is_current(Generation(6)));
    let h2 = h.with_generation(Generation(6));
    assert_eq!(h.generation(), Generation(5));
    assert_eq!((h2.arena(), h2.offset(), h2.len()), (h.arena(), h.offset(), h.len()));
    assert_ne!(h, h2);
}
