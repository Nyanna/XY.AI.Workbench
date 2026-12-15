use crate::f::ensure_report::EnsureReport;
use crate::c::entry_set::EntrySet;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::a::index_op_error::IndexOpError;
use crate::n::index_operations::IndexOperations;
use crate::h::loaded_queue::LoadedQueue;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::mib_index::MIBIndex;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::rig_index_ops::RigIndexOps;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::rig_index_ops_fn::rigIndexOps;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use crate::a::index_op_error::IndexOpError::ArenaExhausted;
use std::sync::atomic::Ordering::SeqCst;

#[test]
fn pending_segments_are_published_before_room_is_made() {
    let r = rigIndexOps(MIBIndex);
    r.put(1..=3);
    let calls = AtomicUsize::new(0);
    let out = r
        .ops
        .load(|_, _| {
            if calls.fetch_add(1, SeqCst) == 0 {
                r.gpu.ensure(&r.range(1..=3))?;
                Err(ArenaExhausted {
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
