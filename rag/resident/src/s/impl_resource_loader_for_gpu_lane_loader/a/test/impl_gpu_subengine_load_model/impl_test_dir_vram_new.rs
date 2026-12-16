use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::counter_vram::COUNTERVram;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::test_dir_vram::TestDirVram;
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
