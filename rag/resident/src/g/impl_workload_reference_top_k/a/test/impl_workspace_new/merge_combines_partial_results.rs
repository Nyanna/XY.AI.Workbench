use crate::a::hit_topk::HitTopk;
use crate::b::ram_source::RamSource;
use crate::c::range_scorer::RangeScorer;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::seg_topk::SEGTopk;
use crate::a::segment_id::SegmentId;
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
fn merge_combines_partial_results() {
    let src = sourceTopk(4);
    let mut a = RangeScorer::new(1, 2);
    let mut b = RangeScorer::new(1, 2);
    a.add_range(&src, SEGTopk, Workspace::new(0, 2), &[1.0, 4.0]).unwrap();
    b.add_range(&src, SEGTopk, Workspace::new(2, 4), &[3.0, 2.0]).unwrap();
    a.merge(b).unwrap();
    assert_eq!(pairs(&a.into_results()[0]), vec![(offTopk(1), 4.0), (offTopk(2), 3.0)]);
}
