use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::q_lane::QLane;
use crate::d::queue::Queue;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_meta_lane::TestMetaLane;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_payload::TestPayload;
use crate::c::ticket::Ticket;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::tk_::Tk;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::entry_with::entry_with;
use std::option::Option;

pub(crate) fn entryLane(queue: &QLane, id: u32, key: Option<&str>, lens: &[usize]) -> Tk {
    entry_with(queue, id, key, lens, true)
}
