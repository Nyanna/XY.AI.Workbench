use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::mem_backend_memory::MemBackendMemory;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::region_memory::regionMemory;

#[test]
fn out_of_bounds_write_leaves_bytes_untouched() {
    let (r, b) = regionMemory(4);
    let err = r.write(3, &[1, 1]).unwrap_err();
    assert!(matches!(err, AccessError::OutOfBounds { .. }));
    assert_eq!(b.calls(), 0);
    let mut out = [0xffu8; 4];
    r.read(0, &mut out).unwrap();
    assert_eq!(out, [0; 4]);
}
