use crate::c::access_region::AccessRegion;
use crate::a::d_type::DType;
use crate::b::layout::Layout;
#[cfg(test)]
use crate::g::materialize::a::impl_tensor_ref_end_bytes::tests::mem_backend_memory::MemBackendMemory;
use crate::d::tensor_ref::TensorRef;
use crate::b::tensor_ref_error::TensorRefError;
#[cfg(test)]
use crate::g::materialize::a::impl_tensor_ref_end_bytes::tests::region_memory::regionMemory;
use std::clone::Clone;

#[test]
fn rank_zero_span_is_element_size() {
    let (r, _) = regionMemory(8);
    let t = TensorRef::with_offset(r.clone(), Layout::contiguous(&[], DType::I64), 0)
        .unwrap();
    assert_eq!(t.end_bytes(), 8);
    assert!(TensorRef::with_offset(r, Layout::contiguous(& [], DType::I64), 1).is_err());
}
