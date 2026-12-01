use crate::a::ensure_summary::EnsureSummary;
use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;
use crate::n::index_operations::IndexOperations;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::mib_index::MIBIndex;
use crate::e::residency_backend::ResidencyBackend;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::rig_index_ops::RigIndexOps;
use crate::d::scope::Scope;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::assemble::assemble;
use std::sync::Arc;

#[test]
fn backend_ensure_errors_become_text() {
    let r = assemble(Arc::new(IndexManager::new(IndexId::new("none"))), MIBIndex);
    let err = ResidencyBackend::ensure(&r.ops, &r.scope(&[1])).unwrap_err();
    assert!(! err.is_empty());
}
