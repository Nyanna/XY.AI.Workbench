use crate::c::deviation::Deviation;
use crate::b::deviation_kind::DeviationKind;
use crate::a::hit_topk::HitTopk;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::seg_reference::SEGReference;
use crate::a::segment_id::SegmentId;
use crate::a::side::Side;
use crate::f::compare_scorers::a::compare_hits::compare_hits;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::hit_reference::hitReference;
use std::ops::Index;

#[test]
fn count_mismatch() {
    let c = [hitReference(0, 1.0)];
    let r = [hitReference(0, 1.0), hitReference(4, 0.5)];
    let d = compare_hits(SEGReference, 0, &c, &r, 1e-5);
    assert_eq!(d.len(), 1);
    assert_eq!(
        d[0].kind, DeviationKind::CountMismatch { candidate_len : 1, reference_len : 2,
        from_rank : 1, missing_on : Side::Candidate, }
    );
    let d = compare_hits(SEGReference, 0, &r, &c, 1e-5);
    assert!(
        matches!(d[0].kind, DeviationKind::CountMismatch { missing_on : Side::Reference,
        .. })
    );
}
