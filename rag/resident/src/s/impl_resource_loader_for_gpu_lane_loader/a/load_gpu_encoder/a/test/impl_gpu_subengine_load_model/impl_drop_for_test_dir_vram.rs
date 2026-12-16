use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::test_dir_vram::TestDirVram;
use std::fs::remove_dir_all;
use std::ops::Drop;

impl Drop for TestDirVram {
    fn drop(&mut self) {
        let _ = remove_dir_all(&self.0);
    }
}
