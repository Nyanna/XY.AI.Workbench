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
fn narrow_layout_errors_are_wrapped() {
    let (r, _) = regionMemory(64);
    let t = TensorRef::new(r, Layout::contiguous(&[4, 3], DType::F32)).unwrap();
    assert_eq!(
        t.narrow(0, 3, 2).unwrap_err(),
        TensorRefError::Layout(LayoutError::NarrowOutOfRange { dim : 0, start : 3, len :
        2, size : 4 })
    );
    assert!(
        matches!(t.narrow(5, 0, 1).unwrap_err(),
        TensorRefError::Layout(LayoutError::DimOutOfRange { .. }))
    );
}
