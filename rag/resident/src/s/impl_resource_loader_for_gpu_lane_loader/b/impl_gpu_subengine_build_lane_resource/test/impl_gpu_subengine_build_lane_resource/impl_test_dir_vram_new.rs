use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::counter_vram::COUNTERVram;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::test_dir_vram::TestDirVram;
use std::sync::atomic::Ordering;
use std::env::temp_dir;
use std::fs::create_dir_all;
use std::sync::atomic::Ordering::SeqCst;

impl TestDirVram {
    pub(crate) fn new() -> TestDirVram {
        let n = COUNTERVram.fetch_add(1, SeqCst);
        let path = temp_dir()
            .join(format!("gpu_vram_{}_{n}", std::process::id()));
        create_dir_all(&path).unwrap();
        TestDirVram(path)
    }
}
