use crate::a::arena_kind::ArenaKind;
use crate::b::region_handle::RegionHandle;
use crate::t::gpu_workspace::GpuWorkspace;
use std::result::Result;
use std::string::String;
use std::string::ToString;

impl GpuWorkspace {
    /// Region for `rows` rows of `dim` F32 values.
    pub(crate) fn allocate_rows(&self, rows: usize, dim: usize) -> Result<RegionHandle, String> {
        let allocator = self
            .allocators
            .allocator(ArenaKind::Workspace)
            .ok_or_else(|| "the workspace arena has no allocator".to_string())?;
        let bytes = rows
            .checked_mul(dim)
            .and_then(|values| values.checked_mul(std::mem::size_of::<f32>()))
            .ok_or_else(|| format!("{rows} rows of {dim} values overflow"))?;
        allocator
            .allocate(bytes.max(1) as u64)
            .map_err(|e| format!("workspace: {e}"))
    }
}
