use crate::a::batch::Batch;
use crate::a::batch_limit::BatchLimit;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::fx_lane::FxLane;
use crate::d::queue::Queue;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::run_log::RunLog;
use crate::d::impl_ticket_wait::a::state_queue::StateQueue;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_meta_lane::TestMetaLane;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_payload::TestPayload;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_runner::TestRunner;
use crate::c::ticket::Ticket;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::cpu_fx::cpu_fx;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::entry_lane::entryLane;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::tokens::tokens;
use std::clone::Clone;
use std::iter::Iterator;
use std::ops::Index;
use std::option::Option::Some;
use std::vec::Vec;

#[test]
fn seed_over_budget_is_accepted_and_nothing_joins() {
    let fx = cpu_fx(tokens(64, 512));
    entryLane(&fx.own, 1, Some("a"), &[10; 5]);
    let row = entryLane(&fx.own, 2, Some("a"), &[10]);
    entryLane(&fx.own, 3, Some("a"), &[]);
    fx.exec_own();
    let runs = fx.runner.runs();
    assert_eq!(runs[0].ids, vec![1, 3]);
    let batches = runs[0].batches.clone().unwrap();
    assert_eq!(batches.len(), 3);
    let mut positions: Vec<u32> = batches
        .iter()
        .flat_map(|b| b.positions().to_vec())
        .collect();
    positions.sort_unstable();
    assert_eq!(positions, vec![0, 1, 2, 3, 4]);
    assert_eq!(row.state(), StateQueue::Pending);
}
