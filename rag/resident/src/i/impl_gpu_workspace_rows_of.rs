use crate::a::arena_kind::ArenaKind;
use crate::a::d_type::DTypeD;
use crate::e::device_result::DeviceResult;
use crate::h::gpu_workspace::GpuWorkspace;
use crate::b::layout::LayoutLayout;
use crate::b::region_handle::RegionHandle;
use crate::d::tensor_ref::TensorRef;
use std::cmp::PartialEq;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use crate::a::arena_kind::ArenaKind::Workspace;

impl GpuWorkspace {
    /// Number of rows of a device output of this workspace that holds rows of `dim` F32 values.
    pub(crate) fn rows_of(&self, result: &DeviceResult, dim: usize) -> Result<usize, String> {
        if result.handle.arena() != Workspace {
            return Err(format!("the device output lives in the {:?} arena", result.handle.arena()));
        }
        let layout = result.tensor.layout();
        match layout.shape() {
            [rows, width] if *width == dim && layout.dtype() == DTypeD::F32 => Ok(*rows),
            shape => Err(format!(
                "the device output holds {shape:?} {:?}, expected rows of {dim} F32",
                layout.dtype()
            )),
        }
    }
}
