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
use std::result::Result::Ok;
use std::sync::atomic::Ordering;

#[test]
fn failing_publications_are_all_tried_and_return_the_first_error() {
    let r = rigIndexOps(MIBIndex);
    r.put(1..=20);
    r.gpu.ensure(&r.range(1..=20)).unwrap();
    r.services.sink.fail.store(true, Ordering::SeqCst);
    let err = r.ops.publish_pending().unwrap_err();
    assert!(matches!(err, IndexOpError::Transfer(_)));
    assert!(r.queue.is_empty());
    assert_eq!(r.gpu.segment_count(), 0);
    r.services.sink.fail.store(false, Ordering::SeqCst);
    r.gpu.ensure(&r.range(1..=20)).unwrap();
    assert_eq!(r.ops.publish_pending(), Ok(3));
}
