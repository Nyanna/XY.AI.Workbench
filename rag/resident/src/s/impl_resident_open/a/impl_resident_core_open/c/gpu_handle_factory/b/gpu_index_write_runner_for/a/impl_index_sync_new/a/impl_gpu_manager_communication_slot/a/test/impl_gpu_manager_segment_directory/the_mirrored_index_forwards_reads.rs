use crate::a::d_type::DType;
use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::b::payload_index::PayloadIndex;
use crate::d::reference_index::ReferenceIndex;
use crate::a::stamp::Stamp;
use std::option::Option::Some;

#[test]
fn the_mirrored_index_forwards_reads() {
    let f = FixtureFixture::new();
    let stamp = f.put(1, 2, 1.0);
    let mirrored = f.manager.mirrored_index().unwrap();
    assert_eq!(mirrored.dtype(), DType::F32);
    assert_eq!(mirrored.stamp(EntryId(1)), Some(stamp));
    assert_eq!(mirrored.stamps(), f.index.stamps());
    assert_eq!(mirrored.read(EntryId(1)), f.index.read(EntryId(1)));
    assert_eq!(mirrored.delete(EntryId(1)).unwrap().is_some(), true);
    assert!(f.index.stamp(EntryId(1)).is_none());
}
