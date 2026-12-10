use crate::f::ensure_report::EnsureReport;
use crate::a::ensure_summary::EnsureSummary;
use crate::c::entry_set::EntrySet;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::n::index_operations::IndexOperations;
use crate::h::loaded_queue::LoadedQueue;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::mib_index::MIBIndex;
use crate::e::residency_backend::ResidencyBackend;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::rig_index_ops::RigIndexOps;
use crate::d::scope::Scope;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::rig_index_ops_fn::rigIndexOps;
use std::iter::Iterator;
use std::result::Result::Ok;
use std::vec::Vec;

#[test]
fn backend_shutdown_releases_every_segment() {
    let r = rigIndexOps(MIBIndex);
    r.put(1..=26);
    ResidencyBackend::ensure(&r.ops, &r.scope(&(1..=24).collect::<Vec<_>>())).unwrap();
    r.gpu.ensure(&r.range(25..=26)).unwrap();
    assert!(! r.queue.is_empty());
    let expected = r.gpu.segment_count() + r.queue.len();
    assert!(r.gpu.segment_count() >= 1);
    assert_eq!(r.ops.shutdown(), Ok(expected));
    assert_eq!(r.gpu.segment_count(), 0);
    assert!(r.queue.is_empty());
    assert_eq!(r.ops.shutdown(), Ok(0));
}
