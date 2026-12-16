use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::counter_subengine::COUNTERSubengine;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::test_dir_subengine::TestDirSubengine;
use std::sync::atomic::Ordering;

impl TestDirSubengine {
    pub(crate) fn new() -> TestDirSubengine {
        let n = COUNTERSubengine.fetch_add(1, Ordering::SeqCst);
        let path = std::env::temp_dir()
            .join(format!("gpu_subengine_{}_{n}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        TestDirSubengine(path)
    }
}
