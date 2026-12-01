use crate::c::access_region::AccessRegion;
use crate::a::d_type::DType;
use crate::b::layout::Layout;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::mem_backend_memory::MemBackendMemory;
use crate::d::tensor_ref::TensorRef;
use crate::b::tensor_ref_error::TensorRefError;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::region_memory::regionMemory;

#[test]
fn narrow_to_empty_at_end_is_valid() {
    let (r, _) = regionMemory(48);
    let t = TensorRef::new(r, Layout::contiguous(&[4, 3], DType::F32)).unwrap();
    let n = t.narrow(0, 4, 0).unwrap();
    assert_eq!(n.offset_bytes(), 48);
    assert_eq!(n.end_bytes(), 48);
}
