use crate::f::allocator::Allocator;
use crate::a::arena_kind::ArenaKind;
use crate::e::bookkeeping::Bookkeeping;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::b::free_error::FreeError;
use crate::a::generation::Generation;
use crate::e::pending::Pending;
use crate::b::region_handle::RegionHandle;
use log::warn;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::vec::Vec;

impl Allocator {
    pub(crate) fn reap_locked(&self, pending: &mut Vec<Pending>) -> usize {
        if pending.is_empty() {
            return 0;
        }
        let mut freed = 0;
        pending
            .retain(|p| match p.event.is_complete() {
                Ok(true) => {
                    match self.bookkeeping.free(self.arena, &p.region) {
                        Ok(()) => freed += 1,
                        Err(e) => {
                            warn!(
                                "deferred free of invalid region arena={:?} offset={} len={} generation={}: {e}",
                                p.region.arena(), p.region.offset(), p.region.len(), p
                                .region.generation().0
                            )
                        }
                    }
                    false
                }
                Ok(false) => true,
                Err(e) => {
                    warn!(
                        "event query failed for pending region arena={:?} offset={} len={} generation={}: {e}",
                        p.region.arena(), p.region.offset(), p.region.len(), p.region
                        .generation().0
                    );
                    true
                }
            });
        freed
    }
}
