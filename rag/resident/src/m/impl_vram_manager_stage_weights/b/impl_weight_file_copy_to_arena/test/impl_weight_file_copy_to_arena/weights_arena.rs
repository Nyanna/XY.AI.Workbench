use crate::b::arena::Arena;
use crate::a::arena_kind::ArenaKind;

pub(crate) fn weights_arena(capacity: u64) -> Arena {
    Arena {
        kind: ArenaKind::Weights,
        capacity,
    }
}
