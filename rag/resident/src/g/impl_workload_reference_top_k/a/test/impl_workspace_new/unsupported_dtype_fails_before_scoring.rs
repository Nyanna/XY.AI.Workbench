use crate::d::compare_error::CompareError;
use crate::d::compare_report::CompareReport;
use crate::a::d_type::DType;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::failing_reference::FailingReference;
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
use std::string::ToString;

#[test]
fn unsupported_dtype_fails_before_scoring() {
    let src = sourceReference(2);
    let ws = [Workspace::new(0, 2)];
    let e = compare_scorers(
        &FailingReference,
        &FailingReference,
        &src,
        SEGReference,
        &ws,
        &batchReference(1),
        1,
        DType::BF16,
        )
        .unwrap_err();
    assert!(matches!(e, CompareError::UnsupportedDType(DType::BF16)));
    assert!(e.to_string().contains("BF16"));
}
