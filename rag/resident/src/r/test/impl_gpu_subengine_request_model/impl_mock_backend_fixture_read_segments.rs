use crate::a::access_error::AccessError;
use crate::a::arena_kind::ArenaKind;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::mem_region::MemRegion;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::mock_backend_fixture::MockBackendFixture;
use crate::b::region_backend::RegionBackend;
use crate::a::lock::lock;
use std::sync::Weak;
use std::vec::Vec;

impl MockBackendFixture {
    pub(crate) fn read_segments(&self, ordinal: u32, offset: u64, len: usize) -> Vec<u8> {
        let region = lock(&self.memory)
            .get(&(ordinal, ArenaKind::IndexSegments))
            .and_then(Weak::upgrade)
            .expect("the IndexSegments arena is reserved");
        let mut out = vec![0u8; len];
        region.read_raw(offset as usize, &mut out).unwrap();
        out
    }
}
