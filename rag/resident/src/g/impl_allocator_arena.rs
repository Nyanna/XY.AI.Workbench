use crate::f::allocator::Allocator;
use crate::a::arena_kind::ArenaKind;

impl Allocator {
    pub(crate) fn arena(&self) -> ArenaKind {
        self.arena
    }
}
