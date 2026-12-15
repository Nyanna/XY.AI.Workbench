use crate::b::arena::Arena;
use crate::a::arena_kind::ArenaKind;
use crate::a::arena_kind::ArenaKind::Staging;
use crate::a::arena_kind::ArenaKind::Weights;

#[test]
fn arena_contains() {
    let a = Arena {
        kind: Weights,
        capacity: 100,
    };
    assert!(a.contains(0, 100));
    assert!(a.contains(100, 0));
    assert!(! a.contains(0, 101));
    assert!(! a.contains(101, 0));
    assert!(! a.contains(u64::MAX, 2));
    assert!(! a.contains(1, u64::MAX));
    let z = Arena {
        kind: Staging,
        capacity: 0,
    };
    assert!(z.contains(0, 0));
    assert!(! z.contains(0, 1));
}
