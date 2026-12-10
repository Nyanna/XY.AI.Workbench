use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::a::payload_ref::PayloadRef;
use crate::d::reference_index::ReferenceIndex;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::vector_fixture::vectorFixture;

impl FixtureFixture {
    /// Writes an entry of `tokens` rows to the index and returns its stamp.
    pub(crate) fn put(&self, id: u64, tokens: usize, seed: f32) -> Stamp {
        self.index
            .write(
                EntryId(id),
                PayloadRef {
                    vector: &vectorFixture(tokens, seed),
                    meta: b"meta",
                },
            )
            .unwrap()
    }
}
