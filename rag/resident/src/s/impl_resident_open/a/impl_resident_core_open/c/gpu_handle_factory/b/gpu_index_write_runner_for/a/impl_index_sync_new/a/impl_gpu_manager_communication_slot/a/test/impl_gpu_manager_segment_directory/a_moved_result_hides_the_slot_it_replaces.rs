use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::r::impl_residency_backend_for_index_operations::a::gap_report_types::GapReportTypes;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::n::impl_gpu_manager_write_back::a::mirror_item::MirrorItem;
use crate::n::impl_gpu_manager_write_back::a::mirror_report::MirrorReport;
use crate::b::slot_ref::SlotRef;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::item_fn::item;
use std::option::Option::Some;

#[test]
fn a_moved_result_hides_the_slot_it_replaces() {
    let f = FixtureFixture::new();
    f.resident(2);
    let old = f.manager.slot_of(EntryId(1)).unwrap();
    let slot = f.fill_slot(1);
    assert_ne!(slot, old);
    f.manager.write_back(&[item(1, 1, 3.0, Some(slot))]).unwrap();
    f.apply();
    assert_eq!(f.manager.slot_of(EntryId(1)), Some(slot));
    assert_eq!(f.manager.run_gap().slots_hidden, 1);
    assert!(!f.is_valid(old));
    assert!(f.is_valid(slot));
}
