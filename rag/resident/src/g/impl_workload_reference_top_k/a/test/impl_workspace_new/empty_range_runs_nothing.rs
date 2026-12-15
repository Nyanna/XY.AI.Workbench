use crate::f::score_range::b::chunk_outcome::ChunkOutcome;
use crate::a::chunk_sizer::ChunkSizer;
use crate::a::preemption_gate::PreemptionGate;
use crate::f::score_range::a::stop_reason::StopReason;
use crate::f::score_range::a::task_class::TaskClass;
use crate::a::workspace::Workspace;
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::fixed_work::fixedWork;
use crate::f::score_range::c::run_chunks::run_chunks::run_chunks;
use std::option::Option::None;
use std::time::Duration;
use crate::f::score_range::a::task_class::TaskClass::Query;

#[test]
fn empty_range_runs_nothing() {
    let g = PreemptionGate::new();
    let r = Workspace::new(5, 5);
    let out = run_chunks::<(), _>(&mut fixedWork(4), r, Duration::ZERO, Query, &g, |_| {
        panic!("no chunk expected")
    })
    .unwrap();
    assert_eq!(out.done_slots, 0);
    assert_eq!(out.rest, r);
    assert_eq!(out.stop, None);
}
