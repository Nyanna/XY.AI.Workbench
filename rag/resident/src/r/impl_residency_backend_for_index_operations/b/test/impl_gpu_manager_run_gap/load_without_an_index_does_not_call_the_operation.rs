use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;
use crate::a::index_op_error::IndexOpError;
use crate::n::index_operations::IndexOperations;
use crate::h::loaded_queue::LoadedQueue;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::mib_index::MIBIndex;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::rig_index_ops::RigIndexOps;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::assemble::assemble;
use std::result::Result::Ok;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;

#[test]
fn load_without_an_index_does_not_call_the_operation() {
    let r = assemble(Arc::new(IndexManager::new(IndexId::new("none"))), MIBIndex);
    let calls = AtomicUsize::new(0);
    let err = r
        .ops
        .load(|_, _| {
            calls.fetch_add(1, Ordering::SeqCst);
            Ok(())
        })
        .unwrap_err();
    assert!(matches!(err, IndexOpError::Transfer(_)));
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    let err = r.ops.reconcile_iteration(|_, _| Ok(())).unwrap_err();
    assert!(matches!(err, IndexOpError::Transfer(_)));
}
