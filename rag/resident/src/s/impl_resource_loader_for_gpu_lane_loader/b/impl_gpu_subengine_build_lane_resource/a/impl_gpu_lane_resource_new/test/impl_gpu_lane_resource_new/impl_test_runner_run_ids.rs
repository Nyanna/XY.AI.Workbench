#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::run_log::RunLog;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_runner::TestRunner;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::vec::Vec;

impl TestRunner {
    pub(crate) fn run_ids(&self) -> Vec<Vec<u32>> {
        self.runs().into_iter().map(|r| r.ids).collect()
    }
}
