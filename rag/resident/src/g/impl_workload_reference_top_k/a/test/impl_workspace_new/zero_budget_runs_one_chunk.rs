use crate::f::score_range::b::chunk_outcome::ChunkOutcome;
use crate::a::chunk_sizer::ChunkSizer;
use crate::a::preemption_gate::PreemptionGate;
use crate::b::query_guard::QueryGuard;
use crate::f::score_range::a::stop_reason::StopReason;
use crate::f::score_range::a::task_class::TaskClass;
use crate::a::workspace::Workspace;
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::fixed_work::fixedWork;
use crate::f::score_range::c::run_chunks::run_chunks::run_chunks;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::time::Duration;
use crate::f::score_range::a::task_class::TaskClass::Indexing;

#[test]
fn zero_budget_runs_one_chunk() {
    let g = PreemptionGate::new();
    let _q = g.enter_query();
    let out = run_chunks::<(), _>(
        &mut fixedWork(4),
        Workspace::new(0, 10),
        Duration::ZERO,
        Indexing,
        &g,
        |_| Ok(()),
    )
    .unwrap();
    assert_eq!(out.done_slots, 4);
    assert_eq!(out.rest, Workspace::new(4, 10));
    assert_eq!(out.stop, Some(StopReason::TimeBudget));
}
