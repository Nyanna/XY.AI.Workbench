use crate::f::allocator::Allocator;
use crate::b::allocator_error::AllocatorError;
use crate::a::arena_kind::ArenaKind;
use crate::e::bookkeeping::Bookkeeping;
use crate::b::free_error::FreeError;
use crate::e::pending::Pending;
use crate::b::region_handle::RegionHandle;
use crate::a::lock::lock;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::result::Result::Err;
use std::result::Result;
use crate::b::allocator_error::AllocatorError::StaleRegion;

impl Allocator {
    /// Immediate free; only for live, non-pending regions of this arena.
    pub(crate) fn free(&self, region: &RegionHandle) -> Result<(), AllocatorError> {
        let pending = lock(&self.pending);
        if region.arena() != self.arena || pending.iter().any(|p| p.region == *region) {
            return Err(StaleRegion);
        }
        self.bookkeeping
            .free(self.arena, region)
            .map_err(|_| StaleRegion)
    }
}
