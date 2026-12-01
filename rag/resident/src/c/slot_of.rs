use crate::a::arena_kind::ArenaKind;

pub(crate) fn slot_of(kind: ArenaKind) -> usize {
    kind.id() as usize
}
