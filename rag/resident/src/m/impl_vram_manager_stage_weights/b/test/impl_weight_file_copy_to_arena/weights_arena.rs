use crate::b::arena::Arena;
use crate::a::arena_kind::ArenaKind;
use crate::a::arena_kind::ArenaKind::Weights;

pub(crate) fn weights_arena(capacity: u64) -> Arena {
    Arena {
        kind: Weights,
        capacity,
    }
}
