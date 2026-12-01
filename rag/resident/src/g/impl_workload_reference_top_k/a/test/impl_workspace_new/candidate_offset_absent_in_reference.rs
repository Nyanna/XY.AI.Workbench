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
use std::option::Option::None;

#[test]
fn candidate_offset_absent_in_reference() {
    let c = [hitReference(99, 1.0)];
    let r = [hitReference(4, 1.0)];
    let d = compare_hits(SEGReference, 0, &c, &r, 1e-5);
    assert_eq!(
        d[0].kind, DeviationKind::RankMismatch { rank : 0, candidate_offset : 99,
        reference_offset : 4, reference_rank_of_candidate : None, }
    );
}
