use crate::a::batch_limit::BatchLimit;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::fx_lane::FxLane;
use crate::d::queue::Queue;
use crate::d::impl_ticket_wait::a::state_queue::StateQueue;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_meta_lane::TestMetaLane;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_payload::TestPayload;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_runner::TestRunner;
use crate::c::ticket::Ticket;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::cpu_fx::cpu_fx;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::entry_lane::entryLane;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::entry_with::entry_with;
use std::option::Option::Some;
use crate::a::batch_limit::BatchLimit::Tasks;

#[test]
fn keys_are_not_mixed_and_filter_is_honoured() {
    let fx = cpu_fx(Tasks(10));
    entryLane(&fx.own, 1, Some("a"), &[]);
    let other_key = entryLane(&fx.own, 2, Some("b"), &[]);
    let filtered = entry_with(&fx.own, 3, Some("a"), &[], false);
    entryLane(&fx.own, 4, Some("a"), &[]);
    fx.exec_own();
    assert_eq!(fx.runner.run_ids(), vec![vec![1, 4]]);
    assert_eq!(other_key.state(), StateQueue::Pending);
    assert_eq!(filtered.state(), StateQueue::Pending);
}
