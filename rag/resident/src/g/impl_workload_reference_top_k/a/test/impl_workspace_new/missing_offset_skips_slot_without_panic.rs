use crate::a::hit_topk::HitTopk;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::hole_source_topk::HoleSourceTopk;
use crate::c::range_scorer::RangeScorer;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::seg_topk::SEGTopk;
use crate::a::segment_id::SegmentId;
use crate::c::top_k_error::TopKError;
use crate::a::workspace::Workspace;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::pairs::pairs;
use std::ops::Index;

#[test]
fn missing_offset_skips_slot_without_panic() {
    let mut rs = RangeScorer::new(1, 5);
    rs.add_range(&HoleSourceTopk, SEGTopk, Workspace::new(0, 3), &[1.0, 9.0, 2.0])
        .unwrap();
    assert_eq!(pairs(&rs.into_results()[0]), vec![(8, 2.0), (0, 1.0)]);
}
