use crate::c::deviation::Deviation;
use crate::b::deviation_kind::DeviationKind;
use crate::a::hit_topk::HitTopk;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::seg_reference::SEGReference;
use crate::a::segment_id::SegmentId;
use crate::f::compare_scorers::a::compare_hits::compare_hits;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::hit_reference::hitReference;
use std::iter::Iterator;
use std::option::Option::Some;

#[test]
fn near_tie_chain_must_be_continuous() {
    let c = [hitReference(12, 1.0), hitReference(4, 1.0), hitReference(8, 1.0)];
    let r = [hitReference(4, 1.0), hitReference(8, 1.0), hitReference(12, 1.0 - 1e-3)];
    let d = compare_hits(SEGReference, 0, &c, &r, 1e-5);
    assert!(
        d.iter().any(| d | matches!(d.kind, DeviationKind::RankMismatch { rank : 0,
        reference_rank_of_candidate : Some(2), .. }))
    );
}
