use crate::a::entry_id::EntryId;
use crate::b::entry_ref::EntryRef;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::a::segment_id::SegmentId;
use crate::b::slot_ref::SlotRef;
use std::option::Option::None;
use std::option::Option::Some;
use std::vec::Vec;

#[test]
fn global_slots_and_entries_are_exact_inverses() {
    let f = FixtureFixture::new();
    f.resident(12);
    let mut seen = Vec::new();
    for id in 1..=12u64 {
        let global = f.manager.global_slot_of(EntryId(id)).unwrap();
        assert_eq!(
            f.manager.entry_at_global_slot(global), Some(EntryRef { entry : EntryId(id),
            section : 0 })
        );
        let slot = f.manager.slot_of(EntryId(id)).unwrap();
        assert!(f.manager.segment_ids().contains(& slot.segment));
        seen.push(global);
    }
    seen.sort_unstable();
    seen.dedup();
    assert_eq!(seen.len(), 12);
    assert_eq!(f.manager.entry_at_global_slot(1_000), None);
}
