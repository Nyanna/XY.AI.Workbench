use crate::a::arena_kind::ArenaKind;
use crate::b::arena_state::ArenaState;
use crate::e::bookkeeping::Bookkeeping;

impl Bookkeeping {
    pub(crate) fn live_bytes(&self, arena: ArenaKind) -> u64 {
        self.lock().get(&arena).map_or(0, |st| st.live_bytes)
    }
}
