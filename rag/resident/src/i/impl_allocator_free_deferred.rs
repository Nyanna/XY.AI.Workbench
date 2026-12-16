use crate::b::allocator_error::AllocatorError::StaleRegion;
use crate::f::allocator::Allocator;
use crate::b::allocator_error::AllocatorError;
use crate::a::arena_kind::ArenaKind;
use crate::e::bookkeeping::Bookkeeping;
use crate::d::event::Event;
use crate::e::pending::Pending;
use crate::b::region_handle::RegionHandle;
use crate::a::lock::lock;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl Allocator {
    /// Marks `region` for release once `event` has completed, then reaps immediately.
    pub(crate) fn free_deferred(
        &self,
        region: &RegionHandle,
        event: Event,
    ) -> Result<(), AllocatorError> {
        let mut pending = lock(&self.pending);
        if region.arena() != self.arena || !self.bookkeeping.is_live(region)
            || pending.iter().any(|p| p.region == *region)
        {
            return Err(StaleRegion);
        }
        pending.push(Pending { region: *region, event });
        self.reap_locked(&mut pending);
        Ok(())
    }
}
