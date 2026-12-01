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
fn add_range_maps_scores_to_slot_offsets() {
    let src = sourceTopk(6);
    let mut rs = RangeScorer::new(2, 2);
    rs.add_range(&src, SEGTopk, Workspace::new(2, 5), &[0.1, 0.9, 0.5, 0.7, 0.2, 0.8])
        .unwrap();
    let out = rs.into_results();
    assert_eq!(pairs(&out[0]), vec![(offTopk(3), 0.9), (offTopk(4), 0.5)]);
    assert_eq!(pairs(&out[1]), vec![(offTopk(4), 0.8), (offTopk(2), 0.7)]);
}
