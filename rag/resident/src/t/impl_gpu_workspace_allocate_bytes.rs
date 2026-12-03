use crate::a::arena_kind::ArenaKind;
use crate::b::region_handle::RegionHandle;
use crate::t::gpu_workspace::GpuWorkspace;
use std::result::Result;
use std::string::String;
use std::string::ToString;

impl GpuWorkspace {
    /// Region of `bytes` bytes (at least one).
    pub(crate) fn allocate_bytes(&self, bytes: usize) -> Result<RegionHandle, String> {
        let allocator = self
            .allocators
            .allocator(ArenaKind::Workspace)
            .ok_or_else(|| "the workspace arena has no allocator".to_string())?;
        allocator
            .allocate(bytes.max(1) as u64)
            .map_err(|e| format!("workspace: {e}"))
    }
}
