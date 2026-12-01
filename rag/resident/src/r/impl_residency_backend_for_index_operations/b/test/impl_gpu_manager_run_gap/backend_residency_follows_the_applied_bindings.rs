use crate::a::ensure_summary::EnsureSummary;
use crate::a::entry_id::EntryId;
use crate::n::index_operations::IndexOperations;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::mib_index::MIBIndex;
use crate::e::residency_backend::ResidencyBackend;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::rig_index_ops::RigIndexOps;
use crate::d::scope::Scope;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::rig_index_ops_fn::rigIndexOps;

#[test]
fn backend_residency_follows_the_applied_bindings() {
    let r = rigIndexOps(MIBIndex);
    r.put(1..=3);
    ResidencyBackend::ensure(&r.ops, &r.scope(&[1, 2, 3])).unwrap();
    assert!(! r.ops.is_resident(EntryId(1)));
    assert_eq!(r.apply(), 3);
    assert!(r.ops.is_resident(EntryId(1)));
    assert!(! r.ops.is_resident(EntryId(99)));
}
