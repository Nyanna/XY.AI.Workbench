use crate::b::arena::Arena;
use crate::a::arena_kind::ArenaKind;
use crate::d::arena_set::ArenaSet;
use crate::c::state_arenas::StateArenas;
use std::option::Option;

impl ArenaSet {
    pub(crate) fn get(&self, k: ArenaKind) -> Option<Arena> {
        self.lock().arenas[k.slot()]
    }
}
