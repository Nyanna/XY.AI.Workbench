use crate::d::compare_error::CompareError;
use crate::d::compare_report::CompareReport;
use crate::a::d_type::DType;
use crate::c::deviation::Deviation;
use crate::b::deviation_kind::DeviationKind;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::fixed_reference::FixedReference;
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
fn differing_scorers_report_but_succeed() {
    let src = sourceReference(3);
    let c = FixedReference(vec![0.1, 0.5, 0.3]);
    let r = FixedReference(vec![0.1, 0.5, 0.2]);
    let ws = [Workspace::new(0, 3)];
    let rep = compare_scorers(&c, &r, &src, SEGReference, &ws, &batchReference(1), 3, DType::F16).unwrap();
    assert!(! rep.is_clean());
    assert!(
        matches!(rep.deviations[0].kind, DeviationKind::ValueMismatch { rank : 1, .. })
    );
}
