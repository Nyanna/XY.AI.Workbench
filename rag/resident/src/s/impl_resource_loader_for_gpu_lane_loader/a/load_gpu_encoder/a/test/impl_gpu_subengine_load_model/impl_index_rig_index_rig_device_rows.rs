use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
use crate::e::device_result::DeviceResult;
use crate::h::gpu_workspace::GpuWorkspace;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::index_rig_index_rig::IndexRigIndexRig;
use crate::b::region_handle::RegionHandle;
use std::iter::Iterator;
use std::vec::Vec;

impl IndexRigIndexRig {
    /// Workspace rows of 384 values, as an earlier GPU step leaves them.
    pub(crate) fn device_rows(&self, rows: &[f32]) -> DeviceResult {
        let count = rows.len() / 384;
        let handle = self.workspace.allocate_rows(count, 384).unwrap();
        let bytes: Vec<u8> = rows.iter().flat_map(|v| v.to_le_bytes()).collect();
        self.workspace.region.write(handle.offset() as usize, &bytes).unwrap();
        self.workspace.device_result(handle, count, 384).unwrap()
    }
}
