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
fn zero_k_scorer_yields_empty_lists() {
    let src = sourceTopk(2);
    let mut rs = RangeScorer::new(2, 0);
    rs.add_range(&src, SEGTopk, Workspace::new(0, 2), &[1.0, 2.0, 3.0, 4.0])
        .unwrap();
    let out = rs.into_results();
    assert_eq!(out.len(), 2);
    assert!(out.iter().all(Vec::is_empty));
}
