use crate::a::ensure_summary::EnsureSummary;
use crate::m::gpu_manager::GpuManager;
use crate::a::index_op_error::IndexOpError;
use crate::n::index_operations::IndexOperations;
use crate::h::loaded_queue::LoadedQueue;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::mib_index::MIBIndex;
use crate::e::residency_backend::ResidencyBackend;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::rig_index_ops::RigIndexOps;
use crate::d::scope::Scope;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::rig_index_ops_fn::rigIndexOps;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering::SeqCst;
use std::sync::atomic::Ordering;

#[test]
fn exhaustion_makes_room_and_retries_once() {
    let r = rigIndexOps(MIBIndex);
    r.put(1..=3);
    r.ops.ensure(&r.scope(&[1, 2, 3])).unwrap();
    assert_eq!(r.gpu.segment_count(), 1);
    let calls = AtomicUsize::new(0);
    let out = r
        .ops
        .load(|_, _| {
            if calls.fetch_add(1, SeqCst) == 0 {
                Err(ArenaExhausted {
                    requested: 1 << 20,
                    available: 0,
                })
            } else {
                Ok(7)
            }
        });
    assert_eq!(out, Ok(7));
    assert_eq!(calls.load(Ordering::SeqCst), 2);
    assert_eq!(r.gpu.segment_count(), 0);
}
