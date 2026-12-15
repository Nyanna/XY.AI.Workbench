use crate::b::arena_capacities::ArenaCapacities;
use crate::a::arena_kind::ArenaKind;
use crate::d::arena_set::ArenaSet;
use crate::c::state_arenas::StateArenas;

impl ArenaSet {
    /// Affects only arenas that are not yet created.
    pub(crate) fn set_capacity(&self, k: ArenaKind, bytes: u64) {
        self.lock().caps.set(k, bytes);
    }
}

#[cfg(test)]
#[path = "test/impl_arena_set_set_capacity.rs"]
mod tests;
