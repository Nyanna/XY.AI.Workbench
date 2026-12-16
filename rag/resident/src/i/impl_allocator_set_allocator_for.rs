use crate::f::allocator::Allocator;
use crate::b::allocator_error::AllocatorError;
use crate::g::allocator_set::AllocatorSet;
use crate::a::arena_kind::ArenaKind;
use crate::b::region_handle::RegionHandle;
use crate::b::allocator_error::AllocatorError::StaleRegion;
use std::result::Result;

impl AllocatorSet {
    /// Allocator of `region.arena`; liveness of the region is not checked.
    pub(crate) fn allocator_for(
        &self,
        region: &RegionHandle,
    ) -> Result<&Allocator, AllocatorError> {
        self.allocator(region.arena()).ok_or(StaleRegion)
    }
}
