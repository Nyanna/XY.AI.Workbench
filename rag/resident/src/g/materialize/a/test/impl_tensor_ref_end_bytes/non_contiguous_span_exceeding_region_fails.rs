use crate::c::access_region::AccessRegion;
use crate::a::d_type::DType;
use crate::b::layout::Layout;
#[cfg(test)]
use crate::g::materialize::a::impl_tensor_ref_end_bytes::tests::mem_backend_memory::MemBackendMemory;
use crate::d::tensor_ref::TensorRef;
use crate::b::tensor_ref_error::TensorRefError;
#[cfg(test)]
use crate::g::materialize::a::impl_tensor_ref_end_bytes::tests::layout_fn::layout;
#[cfg(test)]
use crate::g::materialize::a::impl_tensor_ref_end_bytes::tests::region_memory::regionMemory;

#[test]
fn non_contiguous_span_exceeding_region_fails() {
    let (r, _) = regionMemory(39);
    let l = layout(&[3, 2], &[16, 4], DType::F32);
    assert_eq!(
        TensorRef::new(r, l).unwrap_err(), TensorRefError::ExceedsRegion { required_end :
        40, region_len : 39 }
    );
}
