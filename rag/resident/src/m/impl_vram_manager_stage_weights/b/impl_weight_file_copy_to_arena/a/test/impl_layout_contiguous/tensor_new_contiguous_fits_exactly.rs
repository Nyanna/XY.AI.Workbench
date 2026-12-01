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
fn tensor_new_contiguous_fits_exactly() {
    let (r, _) = regionMemory(24);
    let t = TensorRef::new(r.clone(), Layout::contiguous(&[2, 3], DType::F32)).unwrap();
    assert_eq!(t.offset_bytes(), 0);
    assert_eq!(t.end_bytes(), 24);
    assert_eq!(t.dtype(), DType::F32);
    assert_eq!(t.layout().shape(), & [2, 3]);
    assert!(t.region().same_region(& r));
}
