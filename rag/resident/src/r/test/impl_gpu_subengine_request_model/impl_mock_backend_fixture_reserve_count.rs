use crate::a::arena_kind::ArenaKind;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::mock_backend_fixture::MockBackendFixture;
use crate::a::lock::lock;
use std::cmp::PartialEq;
use std::iter::Iterator;

impl MockBackendFixture {
    pub(crate) fn reserve_count(&self, kind: ArenaKind) -> usize {
        lock(&self.reserved).iter().filter(|(_, k)| *k == kind).count()
    }
}
