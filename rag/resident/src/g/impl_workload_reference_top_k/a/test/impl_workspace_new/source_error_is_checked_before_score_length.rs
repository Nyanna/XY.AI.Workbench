use crate::b::ram_source::RamSource;
use crate::c::range_scorer::RangeScorer;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::seg_topk::SEGTopk;
use crate::a::segment_id::SegmentId;
use crate::b::source_error_query::SourceErrorQuery;
use crate::c::top_k_error::TopKError;
use crate::a::workspace::Workspace;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::source_topk::sourceTopk;

#[test]
fn source_error_is_checked_before_score_length() {
    let src = sourceTopk(1);
    let mut rs = RangeScorer::new(1, 1);
    let err = rs.add_range(&src, SEGTopk, Workspace::new(0, 5), &[]).unwrap_err();
    assert!(matches!(err, TopKError::Source(_)));
}
