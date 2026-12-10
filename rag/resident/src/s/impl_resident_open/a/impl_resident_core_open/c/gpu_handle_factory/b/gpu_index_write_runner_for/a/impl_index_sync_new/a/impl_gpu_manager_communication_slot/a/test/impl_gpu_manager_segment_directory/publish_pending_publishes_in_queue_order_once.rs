use crate::f::ensure_report::EnsureReport;
use crate::c::entry_set::EntrySet;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::a::index_op_error::IndexOpError;
use crate::n::index_operations::IndexOperations;
use crate::h::loaded_queue::LoadedQueue;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::mib_index::MIBIndex;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::rig_index_ops::RigIndexOps;
use crate::a::segment_id::SegmentId;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::rig_index_ops_fn::rigIndexOps;
use std::iter::Iterator;
use std::result::Result::Ok;
use std::vec::Vec;

#[test]
fn publish_pending_publishes_in_queue_order_once() {
    let r = rigIndexOps(MIBIndex);
    r.put(1..=20);
    r.gpu.ensure(&r.range(1..=20)).unwrap();
    assert_eq!(r.queue.len(), 3);
    assert_eq!(r.ops.publish_pending(), Ok(3));
    assert!(r.queue.is_empty());
    let ids: Vec<u64> = r.gpu.segment_ids().iter().map(|id| id.0).collect();
    assert_eq!(ids.len(), 3);
    assert!(ids.windows(2).all(| w | w[0] < w[1]));
    assert_eq!(r.ops.publish_pending(), Ok(0));
    assert_eq!(r.gpu.segment_count(), 3);
}
