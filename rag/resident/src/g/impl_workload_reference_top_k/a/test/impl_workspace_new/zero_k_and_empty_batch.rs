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

#[test]
fn zero_k_and_empty_batch() {
    let src = sourceReference(2);
    let s = FixedReference(vec![0.0, 1.0]);
    let ws = [Workspace::new(0, 2)];
    let rep = compare_scorers(&s, &s, &src, SEGReference, &ws, &batchReference(2), 0, DType::F32).unwrap();
    assert!(rep.is_clean());
    let rep = compare_scorers(&s, &s, &src, SEGReference, &ws, &batchReference(0), 2, DType::F32).unwrap();
    assert!(rep.is_clean());
    assert!(rep.candidate.is_empty() && rep.reference.is_empty());
}
