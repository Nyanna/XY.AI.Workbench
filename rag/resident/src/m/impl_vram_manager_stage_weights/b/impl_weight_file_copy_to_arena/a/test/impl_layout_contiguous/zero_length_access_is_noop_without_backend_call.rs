use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::mem_backend_memory::MemBackendMemory;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::region_memory::regionMemory;

#[test]
fn zero_length_access_is_noop_without_backend_call() {
    let (r, b) = regionMemory(4);
    r.read(4, &mut []).unwrap();
    r.write(0, &[]).unwrap();
    r.write(4, &[]).unwrap();
    assert_eq!(b.calls(), 0);
}
