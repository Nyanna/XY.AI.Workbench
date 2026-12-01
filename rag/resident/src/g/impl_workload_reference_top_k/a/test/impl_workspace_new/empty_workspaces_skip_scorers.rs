use crate::d::compare_error::CompareError;
use crate::d::compare_report::CompareReport;
use crate::a::d_type::DType;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::failing_reference::FailingReference;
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
use std::vec::Vec;

#[test]
fn empty_workspaces_skip_scorers() {
    let src = sourceReference(2);
    let ws = [Workspace::new(1, 1)];
    let rep = compare_scorers(
        &FailingReference,
        &FailingReference,
        &src,
        SEGReference,
        &ws,
        &batchReference(1),
        2,
        DType::F32,
        )
        .unwrap();
    assert!(rep.is_clean());
    assert_eq!(rep.candidate, vec![Vec::<HitTopk>::new()]);
}
