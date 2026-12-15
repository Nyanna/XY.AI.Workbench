use crate::f::ensure_report::EnsureReport;
use crate::c::entry_set::EntrySet;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fake_services::FakeServices;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::a::index_op_error::IndexOpError;
use crate::n::index_operations::IndexOperations;
use crate::h::loaded_queue::LoadedQueue;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::mib_index::MIBIndex;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::rig_index_ops::RigIndexOps;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::switch_sink::SwitchSink;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::rig_index_ops_fn::rigIndexOps;
use std::result::Result::Ok;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

#[test]
fn failing_publications_are_all_tried_and_return_the_first_error() {
    let r = rigIndexOps(MIBIndex);
    r.put(1..=20);
    r.gpu.ensure(&r.range(1..=20)).unwrap();
    r.services.sink.fail.store(true, SeqCst);
    let err = r.ops.publish_pending().unwrap_err();
    assert!(matches!(err, IndexOpError::Transfer(_)));
    assert!(r.queue.is_empty());
    assert_eq!(r.gpu.segment_count(), 0);
    r.services.sink.fail.store(false, SeqCst);
    r.gpu.ensure(&r.range(1..=20)).unwrap();
    assert_eq!(r.ops.publish_pending(), Ok(3));
}
