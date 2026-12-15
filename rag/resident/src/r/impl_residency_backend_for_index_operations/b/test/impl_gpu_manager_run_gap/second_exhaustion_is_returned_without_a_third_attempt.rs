use crate::a::ensure_summary::EnsureSummary;
use crate::a::index_op_error::IndexOpError;
use crate::n::index_operations::IndexOperations;
use crate::h::loaded_queue::LoadedQueue;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::mib_index::MIBIndex;
use crate::e::residency_backend::ResidencyBackend;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::rig_index_ops::RigIndexOps;
use crate::d::scope::Scope;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::rig_index_ops_fn::rigIndexOps;
use std::result::Result::Err;
use std::result::Result;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering::SeqCst;
use std::sync::atomic::Ordering;

#[test]
fn second_exhaustion_is_returned_without_a_third_attempt() {
    let r = rigIndexOps(MIBIndex);
    r.put(1..=3);
    r.ops.ensure(&r.scope(&[1, 2, 3])).unwrap();
    let calls = AtomicUsize::new(0);
    let out: Result<(), _> = r
        .ops
        .load(|_, _| {
            calls.fetch_add(1, SeqCst);
            Err(ArenaExhausted {
                requested: 1 << 20,
                available: 0,
            })
        });
    assert_eq!(
        out, Err(IndexOpError::ArenaExhausted { requested : 1 << 20, available : 0 })
    );
    assert_eq!(calls.load(Ordering::SeqCst), 2);
}
