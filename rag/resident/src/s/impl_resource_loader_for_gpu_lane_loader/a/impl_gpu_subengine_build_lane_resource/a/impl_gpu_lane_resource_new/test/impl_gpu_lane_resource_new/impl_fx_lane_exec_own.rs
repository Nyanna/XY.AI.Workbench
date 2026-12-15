use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::fx_lane::FxLane;
use crate::d::queue::Queue;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_meta_lane::TestMetaLane;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_payload::TestPayload;

impl FxLane {
    pub(crate) fn exec_own(&self) {
        self.exec(&self.own);
    }
}
