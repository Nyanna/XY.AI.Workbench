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
fn nan_scores_are_dropped_in_ranges() {
    let src = sourceTopk(3);
    let mut rs = RangeScorer::new(1, 5);
    rs.add_range(&src, SEGTopk, Workspace::new(0, 3), &[f32::NAN, 1.0, f32::NAN])
        .unwrap();
    assert_eq!(pairs(&rs.into_results()[0]), vec![(offTopk(1), 1.0)]);
}
