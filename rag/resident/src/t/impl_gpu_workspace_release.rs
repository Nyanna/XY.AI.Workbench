use crate::a::arena_kind::ArenaKind;
use crate::b::region_handle::RegionHandle;
use crate::t::gpu_workspace::GpuWorkspace;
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
