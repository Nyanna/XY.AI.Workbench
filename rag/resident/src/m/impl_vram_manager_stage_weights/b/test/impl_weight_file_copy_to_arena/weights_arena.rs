use crate::a::arena_kind::ArenaKind::Weights;
use crate::b::arena::Arena;

pub(crate) fn weights_arena(capacity: u64) -> Arena {
    Arena {
        kind: Weights,
        capacity,
    }
}
