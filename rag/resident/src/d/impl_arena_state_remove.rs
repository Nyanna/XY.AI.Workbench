use crate::b::arena_state::ArenaState;
use crate::a::generation::Generation;
use crate::b::region_handle::RegionHandle;

impl ArenaState {
    pub(crate) fn remove(&mut self, r: &RegionHandle) {
        self.live.remove(&r.offset());
        self.live_bytes -= r.len();
    }
}
