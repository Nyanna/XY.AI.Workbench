use crate::b::arena_state::ArenaState;
use crate::a::generation::Generation;
use std::option::Option::Some;
use std::option::Option;

impl ArenaState {
    pub(crate) fn find_first_fit(&self, capacity: u64, len: u64) -> Option<u64> {
        let mut cursor = 0u64;
        for (&off, &(l, _)) in &self.live {
            if off.saturating_sub(cursor) >= len {
                return Some(cursor);
            }
            cursor = off.saturating_add(l);
        }
        (capacity.saturating_sub(cursor) >= len).then_some(cursor)
    }
}
