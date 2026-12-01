use crate::d::compare_error::CompareError;
use crate::d::compare_report::CompareReport;
use crate::a::d_type::DType;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::fixed_reference::FixedReference;
use crate::a::hit_topk::HitTopk;
use crate::b::query_batch::QueryBatch;
use crate::b::ram_source::RamSource;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::seg_reference::SEGReference;
use crate::a::segment_id::SegmentId;
use crate::a::workspace::Workspace;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::batch_reference::batchReference;
use crate::f::compare_scorers::compare_scorers::compare_scorers;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::source_reference::sourceReference;
use std::ops::Index;

#[test]
fn identical_scorers_are_clean() {
    let src = sourceReference(4);
    let s = FixedReference(vec![0.1, 0.4, 0.3, 0.2]);
    let ws = [Workspace::new(0, 2), Workspace::new(2, 2), Workspace::new(2, 4)];
    let b = batchReference(2);
    let rep = compare_scorers(&s, &s, &src, SEGReference, &ws[..1], &b, 3, DType::F32).unwrap();
    assert!(rep.is_clean());
    assert_eq!(rep.candidate, rep.reference);
    assert_eq!(rep.candidate.len(), 2);
    let rep = compare_scorers(
        &s,
        &s,
        &src,
        SEGReference,
        &[ws[0], ws[1], ws[2]][..2],
        &b,
        3,
        DType::F32,
        )
        .unwrap();
    assert!(rep.is_clean());
    assert_eq!(rep.candidate[0].len(), 2);
}
