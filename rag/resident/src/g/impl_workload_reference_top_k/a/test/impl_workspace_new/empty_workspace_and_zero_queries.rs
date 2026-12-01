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
fn empty_workspace_and_zero_queries() {
    let src = sourceTopk(2);
    let mut rs = RangeScorer::new(2, 3);
    rs.add_range(&src, SEGTopk, Workspace::new(1, 1), &[]).unwrap();
    assert!(rs
        .add_range(&src, SEGTopk, Workspace::new(1, 1), &[1.0])
        .is_err());
    assert!(rs.into_results().iter().all(Vec::is_empty));

    let mut none = RangeScorer::new(0, 3);
    none.add_range(&src, SEGTopk, Workspace::new(0, 2), &[]).unwrap();
    assert!(none
        .add_range(&src, SEGTopk, Workspace::new(0, 2), &[1.0])
        .is_err());
    assert!(none.into_results().is_empty());
}
