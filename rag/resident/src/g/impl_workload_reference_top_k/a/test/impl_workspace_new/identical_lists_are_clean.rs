use crate::c::deviation::Deviation;
use crate::a::hit_topk::HitTopk;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::seg_reference::SEGReference;
use crate::a::segment_id::SegmentId;
use crate::f::compare_scorers::a::compare_hits::compare_hits;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::hit_reference::hitReference;

#[test]
fn identical_lists_are_clean() {
    let l = [hitReference(0, 1.0), hitReference(4, 0.5)];
    assert!(compare_hits(SEGReference, 0, & l, & l, 1e-5).is_empty());
    assert!(compare_hits(SEGReference, 0, & [], & [], 1e-5).is_empty());
}
