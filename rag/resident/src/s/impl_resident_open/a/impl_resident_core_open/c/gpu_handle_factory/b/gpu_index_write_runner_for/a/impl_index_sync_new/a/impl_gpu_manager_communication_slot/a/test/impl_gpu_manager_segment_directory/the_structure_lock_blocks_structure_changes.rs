use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::k::mapping_source::MappingSource;
use crate::r::impl_residency_backend_for_index_operations::a::released_segment::ReleasedSegment;
use crate::a::segment_id::SegmentId;
use std::mem::drop;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;
use std::time::Duration;
use std::sync::atomic::Ordering::SeqCst;
use std::thread::sleep;

#[test]
fn the_structure_lock_blocks_structure_changes() {
    let f = FixtureFixture::new();
    f.resident(3);
    let source = f.manager.mapping_source();
    let finished = AtomicBool::new(false);
    std::thread::scope(|scope| {
        let guard = source.lock_structure();
        let handle = scope.spawn(|| {
            f.manager.release_segment(SegmentId(0)).unwrap();
            finished.store(true, SeqCst);
        });
        sleep(Duration::from_millis(150));
        assert!(!finished.load(Ordering::SeqCst));
        drop(guard);
        handle.join().unwrap();
    });
    assert!(finished.load(Ordering::SeqCst));
}
