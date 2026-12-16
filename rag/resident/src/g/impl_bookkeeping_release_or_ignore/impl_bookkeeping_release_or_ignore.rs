use crate::a::arena_kind::ArenaKind;
use crate::b::arena_state::ArenaState;
use crate::e::bookkeeping::Bookkeeping;
use crate::a::generation::Generation;
use crate::b::region_handle::RegionHandle;
use crate::g::impl_bookkeeping_release_or_ignore::a::release_outcome::ReleaseOutcome;
use crate::g::impl_bookkeeping_release_or_ignore::a::release_outcome::ReleaseOutcome::IgnoredStale;
use crate::g::impl_bookkeeping_release_or_ignore::a::release_outcome::ReleaseOutcome::Released;
use log::debug;
use log::warn;
use std::option::Option::Some;

impl Bookkeeping {
    pub(crate) fn release_or_ignore(&self, region: &RegionHandle) -> ReleaseOutcome {
        let released = {
            let mut guard = self.lock();
            match guard.get_mut(&region.arena()) {
                Some(st) if st.is_live(region) => {
                    st.remove(region);
                    true
                }
                _ => false,
            }
        };
        if released {
            debug!(
                "released arena={:?} offset={} len={}", region.arena(), region.offset(),
                region.len()
            );
            Released
        } else {
            warn!(
                "ignoring stale region arena={:?} offset={} len={} generation={}", region
                .arena(), region.offset(), region.len(), region.generation().0
            );
            IgnoredStale
        }
    }
}
