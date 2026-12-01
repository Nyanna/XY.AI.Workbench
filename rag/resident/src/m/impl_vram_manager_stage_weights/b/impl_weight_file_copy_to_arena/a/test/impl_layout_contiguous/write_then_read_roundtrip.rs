use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::mem_backend_memory::MemBackendMemory;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::region_memory::regionMemory;

#[test]
fn write_then_read_roundtrip() {
    let (r, _) = regionMemory(16);
    r.write(4, &[1, 2, 3, 4]).unwrap();
    let mut out = [0u8; 6];
    r.read(3, &mut out).unwrap();
    assert_eq!(out, [0, 1, 2, 3, 4, 0]);
}
