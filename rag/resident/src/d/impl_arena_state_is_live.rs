use crate::b::arena_state::ArenaState;
use crate::a::generation::Generation;
use crate::b::region_handle::RegionHandle;
use std::cmp::PartialEq;
use std::option::Option::Some;

impl ArenaState {
    pub(crate) fn is_live(&self, r: &RegionHandle) -> bool {
        self.live.get(&r.offset()) == Some(&(r.len(), r.generation()))
    }
}
