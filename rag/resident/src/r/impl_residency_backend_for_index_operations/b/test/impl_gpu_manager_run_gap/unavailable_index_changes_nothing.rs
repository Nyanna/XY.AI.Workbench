use crate::f::allocator::Allocator;
use crate::f::ensure_report::EnsureReport;
use crate::c::entry_set::EntrySet;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::fake_services::FakeServices;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::k::gpu_services::GpuServices;
use crate::h::loaded_queue::LoadedQueue;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::missing_index::MissingIndex;
use crate::g::segment_arena::SegmentArena;
use crate::j::impl_segment_arena_stats::a::segment_stats::SegmentStats;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::build_fixture::buildFixture;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::set::set;
use std::string::ToString;
use std::sync::Arc;

#[test]
fn unavailable_index_changes_nothing() {
    let (services, queue, manager) = buildFixture(Arc::new(MissingIndex));
    let err = manager.ensure(&set(&[1])).unwrap_err();
    assert_eq!(err, GpuManagerError::Index("index is not available".to_string()));
    assert!(queue.is_empty());
    assert_eq!(services.arena().stats().live_segments, 0);
}
