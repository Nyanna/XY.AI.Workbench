use crate::c::access_region::AccessRegion;
use crate::a::d_type_d::DTypeD;
use crate::e::device_result::DeviceResult;
use crate::h::gpu_workspace::GpuWorkspace;
use crate::b::layout_layout::LayoutLayout;
use crate::b::region_handle::RegionHandle;
use crate::d::tensor_ref::TensorRef;
use crate::b::tensor_ref_error::TensorRefError;
use std::clone::Clone;
use std::convert::TryFrom;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;

impl GpuWorkspace {
    /// Device output of `rows` rows of `dim` F32 values held in `handle`.
    pub(crate) fn device_result(
        &self,
        handle: RegionHandle,
        rows: usize,
        dim: usize,
    ) -> Result<DeviceResult, String> {
        let layout = LayoutLayout::contiguous(&[rows, dim], DTypeD::F32);
        let offset = usize::try_from(handle.offset())
            .map_err(|_| {
                format!("workspace offset {} exceeds the address space", handle.offset())
            })?;
        let tensor = TensorRef::with_offset(self.region.clone(), layout, offset)
            .map_err(|e| format!("workspace region: {e}"))?;
        Ok(DeviceResult { handle, tensor })
    }
}
