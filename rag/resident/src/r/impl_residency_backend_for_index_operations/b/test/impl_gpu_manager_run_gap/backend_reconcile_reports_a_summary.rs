use crate::a::ensure_summary::EnsureSummary;
use crate::n::index_operations::IndexOperations;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::mib_index::MIBIndex;
use crate::a::reconcile_summary::ReconcileSummary;
use crate::e::residency_backend::ResidencyBackend;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::rig_index_ops::RigIndexOps;
use crate::d::scope::Scope;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::rig_index_ops_fn::rigIndexOps;

#[test]
fn backend_reconcile_reports_a_summary() {
    let r = rigIndexOps(MIBIndex);
    r.put(1..=3);
    ResidencyBackend::ensure(&r.ops, &r.scope(&[1, 2, 3])).unwrap();
    r.apply();
    let summary = ResidencyBackend::reconcile(&r.ops).unwrap().unwrap();
    assert_eq!(summary.removed, 0);
    assert_eq!(summary.reloaded, 0);
}
