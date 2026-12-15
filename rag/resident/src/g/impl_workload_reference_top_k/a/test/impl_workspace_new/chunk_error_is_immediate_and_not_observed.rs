use crate::f::score_range::b::chunk_outcome::ChunkOutcome;
use crate::a::chunk_sizer::ChunkSizer;
use crate::a::preemption_gate::PreemptionGate;
use crate::f::score_range::a::task_class::TaskClass;
use crate::a::workspace::Workspace;
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::fixed_work::fixedWork;
use crate::f::score_range::c::run_chunks::run_chunks::run_chunks;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::time::Duration;
use crate::f::score_range::a::task_class::TaskClass::Query;

#[test]
fn chunk_error_is_immediate_and_not_observed() {
    let g = PreemptionGate::new();
    let mut sizer = fixedWork(4);
    let mut calls = 0;
    let r = run_chunks(
        &mut sizer,
        Workspace::new(0, 10),
        Duration::from_secs(60),
        Query,
        &g,
        |_| {
            calls += 1;
            if calls == 2 {
                Err("boom")
            } else {
                Ok(())
            }
        },
    );
    assert_eq!(r.unwrap_err(), "boom");
    assert_eq!(calls, 2);
    let mut fresh = fixedWork(4);
    fresh.observe(4, Duration::from_millis(1));
    assert!(sizer.throughput().is_some());
}
