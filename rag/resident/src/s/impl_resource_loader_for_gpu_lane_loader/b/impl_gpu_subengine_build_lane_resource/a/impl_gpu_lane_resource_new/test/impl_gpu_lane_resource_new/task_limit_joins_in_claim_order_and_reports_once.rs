use crate::a::batch::Batch;
use crate::a::batch_limit::BatchLimit;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::fx_lane::FxLane;
use crate::h::gpu_lane_resource::GpuLaneResource;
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
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::tk_::Tk;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::cpu_fx::cpu_fx;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::entry_lane::entryLane;
use std::iter::Iterator;
use std::ops::Index;
use std::option::Option::Some;
use std::sync::atomic::Ordering;
use std::vec::Vec;

#[test]
fn task_limit_joins_in_claim_order_and_reports_once() {
    let fx = cpu_fx(BatchLimit::Tasks(3));
    let tickets: Vec<Tk> = (1..=5).map(|i| entryLane(&fx.own, i, Some("a"), &[2])).collect();
    fx.exec_own();
    assert_eq!(fx.runner.run_ids(), vec![vec![1, 2, 3]]);
    let log = &fx.runner.runs()[0];
    assert!(log.batches.is_none());
    assert_eq!(
        log.spans, vec![RowSpan { first_row : 0, rows : 1 }, RowSpan { first_row : 1,
        rows : 1 }, RowSpan { first_row : 2, rows : 1 },]
    );
    let states: Vec<StateQueue> = tickets.iter().map(Ticket::state).collect();
    assert_eq!(
        states, vec![StateQueue::Succeeded, StateQueue::Succeeded, StateQueue::Succeeded,
                     StateQueue::Pending, StateQueue::Pending]
    );
    assert_eq!(fx.wakes.load(Ordering::SeqCst), 1);
    assert_eq!(fx.res.idle_lanes(), 1);
}
