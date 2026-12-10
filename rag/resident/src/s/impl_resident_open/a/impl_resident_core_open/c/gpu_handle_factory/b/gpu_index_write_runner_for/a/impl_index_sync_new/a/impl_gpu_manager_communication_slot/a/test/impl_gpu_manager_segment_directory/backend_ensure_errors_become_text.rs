use crate::a::ensure_summary::EnsureSummary;
use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;
use crate::n::index_operations::IndexOperations;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::mib_index::MIBIndex;
use crate::e::residency_backend::ResidencyBackend;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::rig_index_ops::RigIndexOps;
use crate::d::scope::Scope;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::assemble::assemble;
use std::sync::Arc;

#[test]
fn backend_ensure_errors_become_text() {
    let r = assemble(Arc::new(IndexManager::new(IndexId::new("none"))), MIBIndex);
    let err = ResidencyBackend::ensure(&r.ops, &r.scope(&[1])).unwrap_err();
    assert!(! err.is_empty());
}
