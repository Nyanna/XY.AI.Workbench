#[cfg(test)]
use crate::n::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::fake_index_scope::FakeIndexScope;
use std::iter::Iterator;

impl FakeIndexScope {
    pub(crate) fn with_entries(mut self, idsScope: &[u64]) -> Self {
        self.entries = idsScope.iter().map(|&i| (i, i + 100)).collect();
        self
    }
}
