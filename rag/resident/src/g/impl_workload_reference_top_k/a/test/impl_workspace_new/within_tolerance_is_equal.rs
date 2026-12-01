use crate::c::deviation::Deviation;
use crate::a::hit_topk::HitTopk;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::seg_reference::SEGReference;
use crate::a::segment_id::SegmentId;
use crate::f::compare_scorers::a::compare_hits::compare_hits;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::hit_reference::hitReference;

#[test]
fn within_tolerance_is_equal() {
    let c = [hitReference(0, 1.0 + 5e-6)];
    let r = [hitReference(0, 1.0)];
    assert!(compare_hits(SEGReference, 0, & c, & r, 1e-5).is_empty());
}
