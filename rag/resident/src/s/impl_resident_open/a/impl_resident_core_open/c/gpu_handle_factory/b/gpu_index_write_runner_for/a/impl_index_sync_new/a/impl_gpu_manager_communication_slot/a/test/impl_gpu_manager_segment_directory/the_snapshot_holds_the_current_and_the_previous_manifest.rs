use crate::f::ensure_report::EnsureReport;
use crate::c::entry_set::EntrySet;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::i::manifest::Manifest;
use crate::j::mapping_snapshot::MappingSnapshot;
use crate::k::mapping_source::MappingSource;
use crate::r::impl_residency_backend_for_index_operations::a::released_segment::ReleasedSegment;
use crate::a::segment_id::SegmentId;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::set::set;
use std::option::Option::Some;

#[test]
fn the_snapshot_holds_the_current_and_the_previous_manifest() {
    let f = FixtureFixture::new();
    let source = f.manager.mapping_source();
    f.resident(3);
    let first = source.snapshot();
    assert_eq!(first.current.generation(), 1);
    assert_eq!(first.previous.as_ref().map(|m| m.generation()), Some(0));
    f.put(100, 2, 1.0);
    f.manager.ensure(&set(&[100])).unwrap();
    f.manager.release_segment(SegmentId(0)).unwrap();
    let second = source.snapshot();
    assert_eq!(second.current.generation(), 2);
    assert_eq!(second.previous.as_ref().map(|m| m.generation()), Some(1));
}
