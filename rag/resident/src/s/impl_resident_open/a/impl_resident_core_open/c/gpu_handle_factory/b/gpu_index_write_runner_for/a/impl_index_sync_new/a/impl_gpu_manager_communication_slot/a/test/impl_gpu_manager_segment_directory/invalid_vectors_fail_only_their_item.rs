use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::d::index::Index;
use crate::n::impl_gpu_manager_write_back::a::mirror_item::MirrorItem;
use crate::n::impl_gpu_manager_write_back::a::mirror_report::MirrorReport;
use crate::d::reference_index::ReferenceIndex;
use crate::b::slot_ref::SlotRef;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::item_fn::item;
use std::option::Option::None;

#[test]
fn invalid_vectors_fail_only_their_item() {
    let f = FixtureFixture::new();
    let bad = MirrorItem { vector: vec![0u8; 5], ..item(1, 2, 1.0, None) };
    let report = f.manager.write_back(&[bad, item(2, 2, 2.0, None)]).unwrap();
    assert_eq!(
        report.failed,
        vec![(EntryId(1), GpuManagerError::InvalidVector { len: 5, row_bytes: 16 })]
    );
    assert_eq!(report.written, vec![(EntryId(2), f.stamp_of(2))]);
    assert!(f.index.stamp(EntryId(1)).is_none());
}
