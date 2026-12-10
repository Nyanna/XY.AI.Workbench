use crate::a::entry_id::EntryId;
use crate::b::entry_ref::EntryRef;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::n::impl_gpu_manager_stats::a::gpu_index_stats::GpuIndexStats;
use crate::m::gpu_manager::GpuManager;
use crate::a::segment_id::SegmentId;
use crate::b::slot_ref::SlotRef;

#[test]
fn empty_manager_reports_nothing() {
    let f = FixtureFixture::new();
    let m = &f.manager;
    assert!(m.segment_ids().is_empty());
    assert_eq!(
        m.stats(), GpuIndexStats { segments : 0, resident_bytes : 0, pending_updates : 0
        }
    );
    assert!(m.slot_of(EntryId(1)).is_none());
    assert!(m.global_slot_of(EntryId(1)).is_none());
    assert!(m.entry_at_global_slot(0).is_none());
    assert!(! m.signal_pending());
}
