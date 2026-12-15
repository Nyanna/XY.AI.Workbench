use crate::c::deviation::Deviation;
use crate::b::deviation_kind::DeviationKind;
use crate::a::hit_topk::HitTopk;
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::seg_reference::SEGReference;
use crate::a::segment_id::SegmentId;
use crate::f::compare_scorers::a::compare_hits::compare_hits;
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::hit_reference::hitReference;
use std::ops::Index;
use crate::b::deviation_kind::DeviationKind::ValueMismatch;

#[test]
fn value_mismatch() {
    let c = [hitReference(0, 1.0)];
    let r = [hitReference(0, 0.9)];
    let d = compare_hits(SEGReference, 3, &c, &r, 1e-5);
    assert_eq!(d.len(), 1);
    assert_eq!(d[0].segment, SEGReference);
    assert_eq!(d[0].query, 3);
    match d[0].kind {
        ValueMismatch { rank, candidate, reference, diff } => {
            assert_eq!(rank, 0);
            assert_eq!(candidate, 1.0);
            assert_eq!(reference, 0.9);
            assert!((diff - 0.1).abs() < 1e-6);
        }
        ref k => panic!("unexpected {k:?}"),
    }
}
