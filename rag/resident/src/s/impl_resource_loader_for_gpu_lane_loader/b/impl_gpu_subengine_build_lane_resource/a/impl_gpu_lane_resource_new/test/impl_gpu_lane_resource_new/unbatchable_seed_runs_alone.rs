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
use std::option::Option::None;
use std::option::Option::Some;
use crate::a::batch_limit::BatchLimit::Tasks;

#[test]
fn unbatchable_seed_runs_alone() {
    let fx = cpu_fx(Tasks(8));
    entryLane(&fx.own, 1, None, &[]);
    let t2 = entryLane(&fx.own, 2, Some("a"), &[]);
    entryLane(&fx.own, 3, Some("a"), &[]);
    fx.exec_own();
    assert_eq!(fx.runner.run_ids(), vec![vec![1]]);
    assert_eq!(t2.state(), StateQueue::Pending);
}
