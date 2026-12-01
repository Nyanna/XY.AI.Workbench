use crate::c::access_region::AccessRegion;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::mem_backend_memory::MemBackendMemory;
use std::clone::Clone;
use std::sync::Arc;

pub(crate) fn regionMemory(len: usize) -> (AccessRegion, Arc<MemBackendMemory>) {
    let b = MemBackendMemory::new(len);
    (AccessRegion::new(b.clone()), b)
}
