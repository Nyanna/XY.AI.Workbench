use crate::a::ensure_summary::EnsureSummary;
use crate::m::gpu_manager::GpuManager;
use crate::a::index_op_error::IndexOpError;
use crate::n::index_operations::IndexOperations;
use crate::h::loaded_queue::LoadedQueue;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::mib_index::MIBIndex;
use crate::e::residency_backend::ResidencyBackend;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::rig_index_ops::RigIndexOps;
use crate::d::scope::Scope;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::rig_index_ops_fn::rigIndexOps;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use crate::a::index_op_error::IndexOpError::ArenaExhausted;
use std::sync::atomic::Ordering::SeqCst;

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
