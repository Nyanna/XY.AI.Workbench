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
fn narrow_moves_offset_by_start_stride() {
    let (r, _) = regionMemory(64);
    let t = TensorRef::with_offset(r.clone(), Layout::contiguous(&[4, 3], DType::F32), 4)
        .unwrap();
    let n = t.narrow(0, 1, 2).unwrap();
    assert_eq!(n.layout().shape(), & [2, 3]);
    assert_eq!(n.offset_bytes(), 4 + 12);
    assert_eq!(n.end_bytes(), 16 + 24);
    assert!(n.region().same_region(& r));
    let c = t.narrow(1, 2, 1).unwrap();
    assert_eq!(c.offset_bytes(), 4 + 8);
    assert_eq!(c.end_bytes(), 12 + 3 * 12 + 4);
}
