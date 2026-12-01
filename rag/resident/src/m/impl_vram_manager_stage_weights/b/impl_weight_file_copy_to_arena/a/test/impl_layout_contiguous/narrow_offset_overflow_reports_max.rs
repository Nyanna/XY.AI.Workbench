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
fn narrow_offset_overflow_reports_max() {
    let (r, _) = regionMemory(64);
    let l = layout(&[2, 0], &[1 << (usize::BITS - 1), 1], DType::U8);
    let t = TensorRef::new(r, l).unwrap();
    assert_eq!(
        t.narrow(0, 2, 0).unwrap_err(), TensorRefError::ExceedsRegion { required_end :
        usize::MAX, region_len : 64 }
    );
}
