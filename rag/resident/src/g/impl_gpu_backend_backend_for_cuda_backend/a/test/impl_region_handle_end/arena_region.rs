use crate::b::arena::Arena;
use crate::a::arena_kind::ArenaKind;

pub(crate) fn arenaRegion(kind: ArenaKind, capacity: u64) -> Arena {
    Arena { kind, capacity }
}
