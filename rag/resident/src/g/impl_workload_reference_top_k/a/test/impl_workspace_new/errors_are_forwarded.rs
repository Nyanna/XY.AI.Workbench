use crate::d::compare_error::CompareError;
use crate::d::compare_report::CompareReport;
use crate::a::d_type::DType;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::failing_reference::FailingReference;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::fixed_reference::FixedReference;
use crate::b::query_batch::QueryBatch;
use crate::b::ram_source::RamSource;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::seg_reference::SEGReference;
use crate::a::segment_id::SegmentId;
use crate::c::top_k_error::TopKError;
use crate::a::workspace::Workspace;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::wrong_len::WrongLen;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::batch_reference::batchReference;
use crate::f::compare_scorers::compare_scorers::compare_scorers;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::source_reference::sourceReference;
use std::cmp::PartialEq;
use std::string::ToString;

#[test]
fn errors_are_forwarded() {
    let src = sourceReference(2);
    let ok = FixedReference(vec![0.0, 1.0]);
    let ws = [Workspace::new(0, 2)];
    let b = batchReference(1);
    let e = compare_scorers(&FailingReference, &ok, &src, SEGReference, &ws, &b, 1, DType::F32)
        .unwrap_err();
    assert!(matches!(& e, CompareError::Candidate(x) if x.to_string() == "boom"));
    let e = compare_scorers(&ok, &FailingReference, &src, SEGReference, &ws, &b, 1, DType::F32)
        .unwrap_err();
    assert!(matches!(& e, CompareError::Reference(x) if x.to_string() == "boom"));
    let e = compare_scorers(&WrongLen, &ok, &src, SEGReference, &ws, &b, 1, DType::F32)
        .unwrap_err();
    assert!(matches!(e, CompareError::TopK(TopKError::ScoreLen { .. })));
}
