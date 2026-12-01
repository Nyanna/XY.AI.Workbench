use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::mem_backend_memory::MemBackendMemory;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::region_memory::regionMemory;

#[test]
fn full_region_access_is_allowed() {
    let (r, _) = regionMemory(4);
    r.write(0, &[1, 2, 3, 4]).unwrap();
    let mut out = [0u8; 4];
    r.read(0, &mut out).unwrap();
    assert_eq!(out, [1, 2, 3, 4]);
}
