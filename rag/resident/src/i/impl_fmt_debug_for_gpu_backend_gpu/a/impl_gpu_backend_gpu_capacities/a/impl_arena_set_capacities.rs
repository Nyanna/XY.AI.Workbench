use crate::b::arena_capacities::ArenaCapacities;
use crate::d::arena_set::ArenaSet;
use crate::c::state_arenas::StateArenas;

impl ArenaSet {
    pub(crate) fn capacities(&self) -> ArenaCapacities {
        self.lock().caps
    }
}

#[cfg(test)]
#[path = "test/impl_arena_set_capacities.rs"]
mod tests;
