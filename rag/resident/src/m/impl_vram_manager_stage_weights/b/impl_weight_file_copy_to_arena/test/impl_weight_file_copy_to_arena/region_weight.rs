use crate::c::access_region::AccessRegion;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::impl_weight_file_copy_to_arena::tests::mem_backend_weight::MemBackendWeight;
use std::sync::Arc;
use std::sync::Mutex;

pub(crate) fn regionWeight(len: usize) -> AccessRegion {
    AccessRegion::new(Arc::new(MemBackendWeight(Mutex::new(vec![0xEE; len]))))
}
