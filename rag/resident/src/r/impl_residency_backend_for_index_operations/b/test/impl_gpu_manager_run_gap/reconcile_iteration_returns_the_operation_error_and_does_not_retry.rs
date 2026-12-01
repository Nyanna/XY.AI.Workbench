use crate::f::ensure_report::EnsureReport;
use crate::c::entry_set::EntrySet;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::fake_services::FakeServices;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::a::index_op_error::IndexOpError;
use crate::n::index_operations::IndexOperations;
use crate::h::loaded_queue::LoadedQueue;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::mib_index::MIBIndex;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::rig_index_ops::RigIndexOps;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::switch_sink::SwitchSink;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::rig_index_ops_fn::rigIndexOps;
use std::result::Result::Err;
use std::result::Result;
use std::sync::atomic::Ordering;

#[test]
fn reconcile_iteration_returns_the_operation_error_and_does_not_retry() {
    let r = rigIndexOps(MIBIndex);
    r.put(1..=3);
    r.services.sink.fail.store(true, Ordering::SeqCst);
    let out: Result<(), _> = r
        .ops
        .reconcile_iteration(|_, _| {
            r.gpu.ensure(&r.range(1..=3))?;
            Err(IndexOpError::ArenaExhausted {
                requested: 1,
                available: 0,
            })
        });
    assert_eq!(out, Err(IndexOpError::ArenaExhausted { requested : 1, available : 0 }));
    assert!(r.queue.is_empty());
}
