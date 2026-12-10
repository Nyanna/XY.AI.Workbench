use crate::f::ensure_report::EnsureReport;
use crate::a::entry_id::EntryId;
use crate::c::entry_set::EntrySet;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::max_tokens_fixture::MAX_TOKENSFixture;
use crate::a::payload_ref::PayloadRef;
use crate::d::reference_index::ReferenceIndex;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::ids_ensure::idsEnsure;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::set::set;

#[test]
fn bad_vectors_fail_only_their_entry() {
    let f = FixtureFixture::new();
    f.put(5, 3, 1.0);
    f.index
        .write(
            EntryId(6),
            PayloadRef {
                vector: &[0u8; 8],
                meta: b"",
            },
        )
        .unwrap();
    f.put(7, 2, 7.0);
    let report = f.manager.ensure(&set(&[5, 6, 7])).unwrap();
    assert_eq!(
        report.failed, vec![(EntryId(5), GpuManagerError::TooManyTokens { tokens : 3, max
        : MAX_TOKENSFixture
        }), (EntryId(6), GpuManagerError::InvalidVector { len : 8, row_bytes
        : 16 }),]
    );
    assert_eq!(idsEnsure(& report.loaded), vec![7]);
}
