#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::counter_vram::COUNTERVram;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::test_dir_vram::TestDirVram;
use std::sync::atomic::Ordering;

impl TestDirVram {
    pub(crate) fn new() -> TestDirVram {
        let n = COUNTERVram.fetch_add(1, Ordering::SeqCst);
        let path = std::env::temp_dir()
            .join(format!("gpu_vram_{}_{n}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        TestDirVram(path)
    }
}
