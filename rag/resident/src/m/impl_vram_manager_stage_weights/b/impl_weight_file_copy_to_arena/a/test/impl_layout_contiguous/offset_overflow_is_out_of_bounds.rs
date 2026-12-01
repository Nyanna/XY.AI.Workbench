use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::mem_backend_memory::MemBackendMemory;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::region_memory::regionMemory;

#[test]
fn offset_overflow_is_out_of_bounds() {
    let (r, b) = regionMemory(4);
    let mut out = [0u8; 2];
    let err = r.read(usize::MAX, &mut out).unwrap_err();
    assert_eq!(
        err, AccessError::OutOfBounds { offset : usize::MAX, len : 2, region_len : 4 }
    );
    assert!(r.write(usize::MAX - 1, & [0, 0, 0]).is_err());
    assert_eq!(b.calls(), 0);
}
