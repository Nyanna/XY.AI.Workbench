use crate::e::device_result::DeviceResult;
use crate::t::impl_batch_runner_for_gpu_index_write_runner::tests::index_rig::IndexRig;

impl IndexRig {
    /// Workspace rows of 384 values, as an earlier GPU step leaves them.
    pub(crate) fn device_rows(&self, rows: &[f32]) -> DeviceResult {
        let count = rows.len() / 384;
        let handle = self.workspace.allocate_rows(count, 384).unwrap();
        let bytes: Vec<u8> = rows.iter().flat_map(|v| v.to_le_bytes()).collect();
        self.workspace.region.write(handle.offset() as usize, &bytes).unwrap();
        self.workspace.device_result(handle, count, 384).unwrap()
    }
}
