use crate::c::deviation::Deviation;
use crate::b::deviation_kind::DeviationKind;
use crate::a::hit_topk::HitTopk;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::seg_reference::SEGReference;
use crate::a::segment_id::SegmentId;
use crate::f::compare_scorers::a::compare_hits::compare_hits;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::hit_reference::hitReference;
use std::ops::Index;
use std::option::Option::Some;

#[test]
fn rank_mismatch_reports_reference_rank() {
    let c = [hitReference(8, 1.0), hitReference(4, 0.5)];
    let r = [hitReference(4, 1.0), hitReference(8, 0.5)];
    let d = compare_hits(SEGReference, 0, &c, &r, 1e-5);
    assert_eq!(d.len(), 2);
    assert_eq!(
        d[0].kind, DeviationKind::RankMismatch { rank : 0, candidate_offset : 8,
        reference_offset : 4, reference_rank_of_candidate : Some(1), }
    );
}
