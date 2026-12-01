use crate::c::access_region::AccessRegion;
use crate::a::d_type::DType;
use crate::b::layout::Layout;
use crate::a::layout_error::LayoutError;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::mem_backend_memory::MemBackendMemory;
use crate::d::tensor_ref::TensorRef;
use crate::b::tensor_ref_error::TensorRefError;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::region_memory::regionMemory;

#[test]
fn transpose_layout_error_is_wrapped() {
    let (r, _) = regionMemory(64);
    let t = TensorRef::new(r, Layout::contiguous(&[2, 3], DType::F32)).unwrap();
    assert_eq!(
        t.transpose(0, 2).unwrap_err(), TensorRefError::Layout(LayoutError::DimOutOfRange
        { dim : 2, rank : 2 })
    );
}
