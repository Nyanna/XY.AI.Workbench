use crate::c::access_region::AccessRegion;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::mem_backend_memory::MemBackendMemory;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::region_memory::regionMemory;

#[test]
fn region_len_and_is_empty() {
    let (r, _) = regionMemory(8);
    assert_eq!(r.len(), 8);
    assert!(! r.is_empty());
    let (e, _) = regionMemory(0);
    assert!(e.is_empty());
}
