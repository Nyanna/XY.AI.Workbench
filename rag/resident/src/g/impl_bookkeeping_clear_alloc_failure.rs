use crate::a::arena_kind::ArenaKind;
use crate::b::arena_state::ArenaState;
use crate::e::bookkeeping::Bookkeeping;
use std::option::Option::Some;

impl Bookkeeping {
    pub(crate) fn clear_alloc_failure(&self, arena: ArenaKind) {
        if let Some(st) = self.lock().get_mut(&arena) {
            st.inject = 0;
        }
    }
}
