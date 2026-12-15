use crate::f::allocator::Allocator;
use crate::b::allocator_error::AllocatorError;
use crate::g::allocator_set::AllocatorSet;
use crate::a::arena_kind::ArenaKind;
use crate::h::gpu_workspace::GpuWorkspace;
use crate::b::region_handle::RegionHandle;
use std::cmp::Ord;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use crate::a::arena_kind::ArenaKind::Workspace;

impl GpuWorkspace {
    /// Region of `bytes` bytes (at least one).
    pub(crate) fn allocate_bytes(&self, bytes: usize) -> Result<RegionHandle, String> {
        let allocator = self
            .allocators
            .allocator(Workspace)
            .ok_or_else(|| "the workspace arena has no allocator".to_string())?;
        allocator
            .allocate(bytes.max(1) as u64)
            .map_err(|e| format!("workspace: {e}"))
    }
}
