use crate::a::ensure_summary::EnsureSummary;
use crate::a::entry_id::EntryId;
use crate::m::gpu_manager::GpuManager;
use crate::a::index_op_error::IndexOpError;
use crate::n::index_operations::IndexOperations;
use crate::h::loaded_queue::LoadedQueue;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::mib_index::MIBIndex;
use crate::e::residency_backend::ResidencyBackend;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::rig_index_ops::RigIndexOps;
use crate::d::scope::Scope;
use crate::a::segment_id::SegmentId;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::rig_index_ops_fn::rigIndexOps;
use std::clone::Clone;
use std::iter::Iterator;
use std::sync::Arc;
use std::thread;
use std::vec::Vec;

#[test]
fn concurrent_loads_publish_every_segment_once() {
    let r = Arc::new(rigIndexOps(MIBIndex));
    r.put(1..=32);
    let handles: Vec<_> = (0..4u64)
        .map(|i| {
            let r = Arc::clone(&r);
            thread::spawn(move || {
                let ids: Vec<u64> = (i * 8 + 1..=i * 8 + 8).collect();
                ResidencyBackend::ensure(&r.ops, &r.scope(&ids)).unwrap();
                r.ops.publish_pending().unwrap();
            })
        })
        .collect();
    for handle in handles {
        handle.join().unwrap();
    }
    assert!(r.queue.is_empty());
    r.apply();
    for id in 1..=32 {
        assert!(r.ops.is_resident(EntryId(id)), "entry {id}");
    }
    let ids: Vec<u64> = r.gpu.segment_ids().iter().map(|id| id.0).collect();
    assert!(ids.windows(2).all(| w | w[0] < w[1]));
}
