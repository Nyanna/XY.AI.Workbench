use crate::h::gpu_workspace::GpuWorkspace;
use crate::b::region_handle::RegionHandle;
use std::result::Result;
use std::string::String;
use std::mem::size_of;

impl GpuWorkspace {
    /// Region for `rows` rows of `dim` F32 values.
    pub(crate) fn allocate_rows(
        &self,
        rows: usize,
        dim: usize,
    ) -> Result<RegionHandle, String> {
        let bytes = rows
            .checked_mul(dim)
            .and_then(|values| values.checked_mul(size_of::<f32>()))
            .ok_or_else(|| format!("{rows} rows of {dim} values overflow"))?;
        self.allocate_bytes(bytes)
    }
}
