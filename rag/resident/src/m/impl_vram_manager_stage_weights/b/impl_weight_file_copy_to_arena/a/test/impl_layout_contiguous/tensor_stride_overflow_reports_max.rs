use crate::c::access_region::AccessRegion;
use crate::a::d_type::DType;
use crate::b::layout::Layout;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::mem_backend_memory::MemBackendMemory;
use crate::d::tensor_ref::TensorRef;
use crate::b::tensor_ref_error::TensorRefError;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::layout_fn::layout;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::region_memory::regionMemory;

#[test]
fn tensor_stride_overflow_reports_max() {
    let (r, _) = regionMemory(32);
    let l = layout(&[usize::MAX, 2], &[usize::MAX, 1], DType::U8);
    let err = TensorRef::new(r, l).unwrap_err();
    assert_eq!(
        err, TensorRefError::ExceedsRegion { required_end : usize::MAX, region_len : 32 }
    );
}
