use crate::a::entry_id::EntryId;
use crate::b::eviction_decision::EvictionDecision;
use crate::a::eviction_error::EvictionError;
use crate::f::eviction_outcome::EvictionOutcome;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fake_services::FakeServices;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::k::gpu_services::GpuServices;
use crate::i::manifest::Manifest;
use crate::j::manifest_store::ManifestStore;
use crate::b::slot_ref::SlotRef;

#[test]
fn make_room_evicts_until_the_need_fits() {
    let f = FixtureFixture::new();
    f.resident(3);
    let err = f.manager.make_room(u64::MAX / 2).unwrap_err();
    assert!(matches!(err, EvictionError::Exhausted { .. }));
    assert_eq!(f.manager.segment_count(), 1);
    let outcome = f.manager.make_room(1 << 20).unwrap();
    assert_eq!(outcome.decisions.len(), 1);
    assert_eq!(f.manager.segment_count(), 0);
    assert_eq!(f.services.manifests().current().len(), 0);
    assert!(f.manager.slot_of(EntryId(2)).is_none());
}
