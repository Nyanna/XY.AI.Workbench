use crate::a::arena_kind::ArenaKind;

impl ArenaKind {
    pub(crate) fn slot(self) -> usize {
        self as usize
    }
}
