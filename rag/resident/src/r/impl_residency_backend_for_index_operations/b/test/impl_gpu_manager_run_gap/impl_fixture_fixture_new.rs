#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::fixture_fixture::FixtureFixture;
use crate::a::mib_arenas::MIBArenas;

impl FixtureFixture {
    pub(crate) fn new() -> FixtureFixture {
        FixtureFixture::with_capacity(MIBArenas)
    }
}
