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
use std::option::Option::Some;
use std::result::Result::Err;
use std::time::Duration;

#[test]
fn score_error_stops_with_prior_chunks_kept() {
    let src = sourceWork(10);
    let b = batchWork(1);
    let g = PreemptionGate::new();
    let mut rs = RangeScorer::new(1, 20);
    let r = score_range(
        &mut fixedWork(3),
        &Ramp { fail_at: Some(6), queries: 1 },
        &src,
        &b,
        SEGWork,
        Workspace::new(0, 10),
        Duration::from_secs(60),
        TaskClass::Query,
        &g,
        &mut rs,
    );
    assert!(matches!(r, Err(ChunkError::Score(_))));
    assert_eq!(rs.into_results()[0].len(), 6);
}
