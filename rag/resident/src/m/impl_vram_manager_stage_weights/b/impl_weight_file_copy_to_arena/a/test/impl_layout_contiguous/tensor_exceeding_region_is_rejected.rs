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
fn tensor_exceeding_region_is_rejected() {
    let (r, _) = regionMemory(23);
    let err = TensorRef::new(r, Layout::contiguous(&[2, 3], DType::F32)).unwrap_err();
    assert_eq!(
        err, TensorRefError::ExceedsRegion { required_end : 24, region_len : 23 }
    );
}
