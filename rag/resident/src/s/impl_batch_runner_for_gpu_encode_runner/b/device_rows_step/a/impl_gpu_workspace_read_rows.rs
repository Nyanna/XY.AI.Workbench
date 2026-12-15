use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
use crate::e::device_result::DeviceResult;
use crate::h::gpu_workspace::GpuWorkspace;
use crate::d::tensor_ref::TensorRef;
use std::iter::Iterator;
use std::mem::size_of;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::vec::Vec;

impl GpuWorkspace {
    /// Host copy of a device output of rows of `dim` F32 values, row-major.
    pub(crate) fn read_rows(&self, result: &DeviceResult, dim: usize) -> Result<Vec<f32>, String> {
        let rows = self.rows_of(result, dim)?;
        let mut bytes = vec![0u8; rows * dim * std::mem::size_of::<f32>()];
        result
            .tensor
            .region()
            .read(result.tensor.offset_bytes(), &mut bytes)
            .map_err(|e| format!("workspace read: {e}"))?;
        Ok(bytes
            .chunks_exact(size_of::<f32>())
            .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
            .collect())
    }
}
