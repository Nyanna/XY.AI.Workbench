use crate::a::arena_count::ARENA_COUNT;
use crate::b::arena::Arena;
use crate::b::arena_capacities::ArenaCapacities;
use std::option::Option;

pub(crate) struct StateArenas {
    pub(crate) caps: ArenaCapacities,
    pub(crate) arenas: [Option<Arena>; ARENA_COUNT],
}
