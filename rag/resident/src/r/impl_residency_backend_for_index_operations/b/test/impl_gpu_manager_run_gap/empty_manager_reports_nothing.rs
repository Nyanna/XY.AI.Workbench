use crate::a::entry_id::EntryId;
use crate::b::entry_ref::EntryRef;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::fixture_fixture::FixtureFixture;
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
