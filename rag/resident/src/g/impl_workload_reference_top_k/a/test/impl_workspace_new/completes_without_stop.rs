use crate::f::score_range::b::chunk_outcome::ChunkOutcome;
use crate::a::chunk_sizer::ChunkSizer;
use crate::a::preemption_gate::PreemptionGate;
use crate::f::score_range::a::stop_reason::StopReason;
use crate::f::score_range::a::task_class::TaskClass;
use crate::a::workspace::Workspace;
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::fixed_work::fixedWork;
use crate::f::score_range::c::run_chunks::run_chunks::run_chunks;
use std::option::Option::None;
use std::result::Result::Ok;
use std::time::Duration;
use std::vec::Vec;
use crate::f::score_range::a::task_class::TaskClass::Indexing;

#[test]
fn completes_without_stop() {
    let g = PreemptionGate::new();
    let mut seen = Vec::new();
    let out = run_chunks::<(), _>(
        &mut fixedWork(4),
        Workspace::new(2, 12),
        Duration::from_secs(60),
        Indexing,
        &g,
        |c| {
            seen.push((c.start(), c.end()));
            Ok(())
        },
    )
    .unwrap();
    assert_eq!(seen, vec![(2, 6), (6, 10), (10, 12)]);
    assert_eq!(out.done_slots, 10);
    assert!(out.rest.is_empty());
    assert_eq!(out.stop, None);
}
