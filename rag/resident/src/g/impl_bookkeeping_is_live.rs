use crate::a::arena_kind::ArenaKind;
use crate::b::arena_state::ArenaState;
use crate::e::bookkeeping::Bookkeeping;
use crate::b::region_handle::RegionHandle;

impl Bookkeeping {
    pub(crate) fn is_live(&self, region: &RegionHandle) -> bool {
        self.lock().get(&region.arena()).is_some_and(|st| st.is_live(region))
    }
}
