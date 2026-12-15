use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::test_dir_subengine::TestDirSubengine;
use std::ops::Drop;
use std::fs::remove_dir_all;

impl Drop for TestDirSubengine {
    fn drop(&mut self) {
        let _ = remove_dir_all(&self.0);
    }
}
