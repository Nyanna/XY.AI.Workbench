use crate::b::arena::Arena;
use crate::a::arena_kind::ArenaKind;
use crate::d::staging_error::StagingError;
use crate::g::staging_ring::StagingRing;
use std::option::Option::Some;
use crate::a::arena_kind::ArenaKind::Staging;

#[test]
fn invalid_config() {
    assert_eq!(StagingRing::new(0, 8).err(), Some(StagingError::InvalidConfig));
    let a = Arena {
        kind: Staging,
        capacity: 100,
    };
    assert_eq!(StagingRing::from_arena(& a, 0).err(), Some(StagingError::InvalidConfig));
    let r = StagingRing::from_arena(&a, 3).unwrap();
    assert_eq!(r.slot_size(), 33);
    assert_eq!(r.slot_count(), 3);
    assert!(StagingRing::new(2, 0).is_ok());
}
