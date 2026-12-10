use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::d::index::Index;
use crate::d::reference_index::ReferenceIndex;
use crate::a::stamp::Stamp;

impl FixtureFixture {
    pub(crate) fn stamp_of(&self, id: u64) -> Stamp {
        self.index.stamp(EntryId(id)).unwrap()
    }
}
