use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::test_dir_vram::TestDirVram;
use std::ops::Drop;
use std::fs::remove_dir_all;

impl Drop for TestDirVram {
    fn drop(&mut self) {
        let _ = remove_dir_all(&self.0);
    }
}
