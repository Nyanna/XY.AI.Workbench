use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::fixture_fixture::FixtureFixture;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::a::payload_ref::PayloadRef;
use crate::d::reference_index::ReferenceIndex;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::vector_fixture::vectorFixture;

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
