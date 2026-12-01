use crate::a::access_error::AccessError;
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
fn narrow_views_address_the_same_bytes() {
    let (r, _) = regionMemory(24);
    let t = TensorRef::new(r.clone(), Layout::contiguous(&[3, 2], DType::F32)).unwrap();
    let n = t.narrow(0, 2, 1).unwrap();
    n.region().write(n.offset_bytes(), &[1, 2, 3, 4, 5, 6, 7, 8]).unwrap();
    let mut out = [0u8; 8];
    r.read(16, &mut out).unwrap();
    assert_eq!(out, [1, 2, 3, 4, 5, 6, 7, 8]);
}
