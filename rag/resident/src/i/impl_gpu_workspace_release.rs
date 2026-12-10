use crate::f::allocator::Allocator;
use crate::b::allocator_error::AllocatorError;
use crate::g::allocator_set::AllocatorSet;
use crate::a::arena_kind::ArenaKind;
use crate::h::gpu_workspace::GpuWorkspace;
use crate::b::region_handle::RegionHandle;
use log::warn;
use std::option::Option::Some;
use std::result::Result::Err;

impl GpuWorkspace {
    /// Returns a region whose device work has completed to the workspace.
    pub(crate) fn release(&self, handle: RegionHandle) {
        if let Some(allocator) = self.allocators.allocator(ArenaKind::Workspace) {
            if let Err(e) = allocator.free(&handle) {
                log::warn!("workspace region {handle:?} was not released: {e}");
            }
        }
    }
}
