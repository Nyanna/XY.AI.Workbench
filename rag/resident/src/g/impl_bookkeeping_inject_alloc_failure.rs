use crate::a::arena_kind::ArenaKind;
use crate::b::arena_state::ArenaState;
use crate::e::bookkeeping::Bookkeeping;

impl Bookkeeping {
    /// The next `count` calls of `allocate` on `arena` fail with `OutOfSpace`.
    pub(crate) fn inject_alloc_failure(&self, arena: ArenaKind, count: u32) {
        self.lock().entry(arena).or_default().inject = count;
    }
}
