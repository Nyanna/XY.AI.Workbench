use crate::a::hit_topk::HitTopk;
use crate::b::ram_source::RamSource;
use crate::c::range_scorer::RangeScorer;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::seg_topk::SEGTopk;
use crate::a::segment_id::SegmentId;
use crate::c::top_k_error::TopKError;
use crate::a::workspace::Workspace;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::source_topk::sourceTopk;
use std::iter::Iterator;
use std::vec::Vec;

#[test]
fn add_range_rejects_wrong_score_length_and_keeps_state() {
    let src = sourceTopk(4);
    let mut rs = RangeScorer::new(2, 3);
    let err = rs
        .add_range(&src, SEGTopk, Workspace::new(0, 2), &[1.0, 2.0, 3.0])
        .unwrap_err();
    assert_eq!(err, TopKError::ScoreLen { expected: 4, got: 3 });
    assert!(rs.into_results().iter().all(Vec::is_empty));
}
