use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::fixture_fixture::FixtureFixture;
use crate::d::index::Index;
use crate::d::reference_index::ReferenceIndex;
use crate::a::stamp::Stamp;

impl FixtureFixture {
    pub(crate) fn stamp_of(&self, id: u64) -> Stamp {
        self.index.stamp(EntryId(id)).unwrap()
    }
}
