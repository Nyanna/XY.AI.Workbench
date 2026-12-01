use crate::f::ensure_report::EnsureReport;
use crate::c::entry_set::EntrySet;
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
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::rig_index_ops_fn::rigIndexOps;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;

#[test]
fn pending_segments_are_published_before_room_is_made() {
    let r = rigIndexOps(MIBIndex);
    r.put(1..=3);
    let calls = AtomicUsize::new(0);
    let out = r
        .ops
        .load(|_, _| {
            if calls.fetch_add(1, Ordering::SeqCst) == 0 {
                r.gpu.ensure(&r.range(1..=3))?;
                Err(IndexOpError::ArenaExhausted {
                    requested: 1 << 20,
                    available: 0,
                })
            } else {
                Ok(())
            }
        });
    assert_eq!(out, Ok(()));
    assert!(r.queue.is_empty());
    assert_eq!(r.gpu.segment_count(), 0);
}
