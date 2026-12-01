use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::mem_backend_memory::MemBackendMemory;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::region_memory::regionMemory;

#[test]
fn zero_length_access_past_end_fails() {
    let (r, b) = regionMemory(4);
    let err = r.read(5, &mut []).unwrap_err();
    assert_eq!(err, AccessError::OutOfBounds { offset : 5, len : 0, region_len : 4 });
    assert!(r.write(usize::MAX, & []).is_err());
    assert_eq!(b.calls(), 0);
}
