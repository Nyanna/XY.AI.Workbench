use crate::a::arena_count::ARENA_COUNT;
use crate::b::arena::Arena;
use crate::b::arena_capacities::ArenaCapacities;
use crate::d::arena_set::ArenaSet;
use crate::c::state_arenas::StateArenas;
use std::option::Option::None;
use std::sync::Mutex;

impl ArenaSet {
    pub(crate) fn new(caps: ArenaCapacities) -> Self {
        ArenaSet {
            state: Mutex::new(StateArenas {
                caps,
                arenas: [None; ARENA_COUNT],
            }),
        }
    }
}
