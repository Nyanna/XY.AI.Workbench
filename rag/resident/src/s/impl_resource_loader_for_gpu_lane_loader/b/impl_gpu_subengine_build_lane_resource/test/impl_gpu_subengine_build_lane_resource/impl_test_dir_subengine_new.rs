use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::counter_subengine::COUNTERSubengine;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::test_dir_subengine::TestDirSubengine;
use std::sync::atomic::Ordering;
use std::env::temp_dir;
use std::fs::create_dir_all;
use std::sync::atomic::Ordering::SeqCst;

impl TestDirSubengine {
    pub(crate) fn new() -> TestDirSubengine {
        let n = COUNTERSubengine.fetch_add(1, SeqCst);
        let path = temp_dir()
            .join(format!("gpu_subengine_{}_{n}", std::process::id()));
        create_dir_all(&path).unwrap();
        TestDirSubengine(path)
    }
}
