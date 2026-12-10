use crate::a::arena_kind::ArenaKind;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mock_backend_fixture::MockBackendFixture;
use crate::a::lock::lock;
use std::cmp::PartialEq;
use std::iter::Iterator;

impl MockBackendFixture {
    pub(crate) fn reserve_count(&self, kind: ArenaKind) -> usize {
        lock(&self.reserved).iter().filter(|(_, k)| *k == kind).count()
    }
}
