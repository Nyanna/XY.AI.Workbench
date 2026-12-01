#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::boom::Boom;
use crate::d::chunk_error::ChunkError;
use crate::f::score_range::b::chunk_outcome::ChunkOutcome;
use crate::a::chunk_sizer::ChunkSizer;
use crate::a::hit_topk::HitTopk;
use crate::a::preemption_gate::PreemptionGate;
use crate::b::query_batch::QueryBatch;
use crate::b::ram_source::RamSource;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::ramp::Ramp;
use crate::c::range_scorer::RangeScorer;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::seg_work::SEGWork;
use crate::a::segment_id::SegmentId;
use crate::f::score_range::a::task_class::TaskClass;
use crate::a::workspace::Workspace;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::batch_work::batchWork;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::fixed_work::fixedWork;
use crate::f::score_range::score_range::score_range;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::source_work::sourceWork;
use std::ops::Index;
use std::option::Option::None;
use std::time::Duration;

#[test]
fn score_range_accumulates_all_chunks() {
    let src = sourceWork(10);
    let b = batchWork(2);
    let g = PreemptionGate::new();
    let mut rs = RangeScorer::new(2, 3);
    let out = score_range(
        &mut fixedWork(3),
        &Ramp { fail_at: None, queries: 2 },
        &src,
        &b,
        SEGWork,
        Workspace::new(0, 10),
        Duration::from_secs(60),
        TaskClass::Query,
        &g,
        &mut rs,
    )
    .unwrap();
    assert_eq!(out.done_slots, 10);
    let res = rs.into_results();
    assert_eq!(res.len(), 2);
    assert_eq!(res[0].len(), 3);
    assert_eq!(res[0][0].score, 9.0);
    assert_eq!(res[1][0].score, 9.5);
}
