use crate::a::batch::Batch;
use crate::a::batch_limit::BatchLimit;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::fx_lane::FxLane;
use crate::d::queue::Queue;
use crate::a::row_span::RowSpan;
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
use std::ops::Index;
use std::option::Option::Some;

#[test]
fn token_budget_rejection_does_not_end_scan() {
    let fx = cpu_fx(tokens(128, 512));
    entryLane(&fx.own, 1, Some("a"), &[10]);
    let too_many = entryLane(&fx.own, 2, Some("a"), &[10, 10, 10, 10]);
    entryLane(&fx.own, 3, Some("a"), &[10]);
    let too_long = entryLane(&fx.own, 4, Some("a"), &[100]);
    entryLane(&fx.own, 5, Some("a"), &[]);
    entryLane(&fx.own, 6, Some("a"), &[10]);
    fx.exec_own();
    let runs = fx.runner.runs();
    assert_eq!(runs[0].ids, vec![1, 3, 5, 6]);
    assert_eq!(
        runs[0].spans, vec![RowSpan { first_row : 0, rows : 1 }, RowSpan { first_row : 1,
        rows : 1 }, RowSpan { first_row : 2, rows : 0 }, RowSpan { first_row : 2, rows :
        1 },]
    );
    let batches = runs[0].batches.clone().unwrap();
    assert_eq!(batches.len(), 1);
    assert_eq!(batches[0].rows(), 3);
    assert_eq!(batches[0].seq_len(), 32);
    let mut positions = batches[0].positions().to_vec();
    positions.sort_unstable();
    assert_eq!(positions, vec![0, 1, 2]);
    assert_eq!(too_many.state(), StateQueue::Pending);
    assert_eq!(too_long.state(), StateQueue::Pending);
}
