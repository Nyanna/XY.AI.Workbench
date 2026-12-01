use crate::a::arena_kind::ArenaKind;

impl ArenaKind {
    pub(crate) fn id(self) -> u32 {
        self as u32
    }
}
