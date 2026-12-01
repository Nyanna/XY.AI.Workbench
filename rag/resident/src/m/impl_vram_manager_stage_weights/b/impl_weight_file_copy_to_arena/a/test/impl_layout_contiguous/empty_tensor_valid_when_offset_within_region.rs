use crate::c::access_region::AccessRegion;
use crate::a::d_type::DType;
use crate::b::layout::Layout;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::mem_backend_memory::MemBackendMemory;
use crate::d::tensor_ref::TensorRef;
use crate::b::tensor_ref_error::TensorRefError;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::region_memory::regionMemory;
use std::clone::Clone;

#[test]
fn empty_tensor_valid_when_offset_within_region() {
    let (r, _) = regionMemory(4);
    let l = Layout::contiguous(&[0, 5], DType::F32);
    let t = TensorRef::with_offset(r.clone(), l.clone(), 4).unwrap();
    assert_eq!(t.end_bytes(), 4);
    assert_eq!(
        TensorRef::with_offset(r, l, 5).unwrap_err(), TensorRefError::ExceedsRegion {
        required_end : 5, region_len : 4 }
    );
}
