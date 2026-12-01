use crate::a::hit_topk::HitTopk;
use crate::b::ram_source::RamSource;
use crate::c::range_scorer::RangeScorer;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::seg_topk::SEGTopk;
use crate::a::segment_id::SegmentId;
use crate::b::source_error_query::SourceErrorQuery;
use crate::c::top_k_error::TopKError;
use crate::a::workspace::Workspace;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::off_topk::offTopk;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::pairs::pairs;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::source_topk::sourceTopk;
use std::ops::Index;

#[test]
fn add_range_rejects_bad_range_and_keeps_state() {
    let src = sourceTopk(3);
    let mut rs = RangeScorer::new(1, 2);
    rs.add_range(&src, SEGTopk, Workspace::new(0, 1), &[1.0]).unwrap();
    let err = rs
        .add_range(&src, SEGTopk, Workspace::new(1, 4), &[1.0, 2.0, 3.0])
        .unwrap_err();
    assert!(matches!(err, TopKError::Source(_)));
    let err = rs
        .add_range(&src, SegmentId(99), Workspace::new(0, 1), &[1.0])
        .unwrap_err();
    assert!(matches!(err, TopKError::Source(_)));
    assert_eq!(pairs(&rs.into_results()[0]), vec![(offTopk(0), 1.0)]);
}
