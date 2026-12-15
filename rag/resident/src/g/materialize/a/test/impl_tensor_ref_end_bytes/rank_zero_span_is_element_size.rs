use crate::c::access_region::AccessRegion;
use crate::a::d_type_d::DTypeD;
use crate::b::layout_layout::LayoutLayout;
use crate::g::materialize::a::impl_tensor_ref_end_bytes::tests::mem_backend_memory::MemBackendMemory;
use crate::d::tensor_ref::TensorRef;
use crate::b::tensor_ref_error::TensorRefError;
use crate::g::materialize::a::impl_tensor_ref_end_bytes::tests::region_memory::regionMemory;
use std::clone::Clone;

#[test]
fn rank_zero_span_is_element_size() {
    let (r, _) = regionMemory(8);
    let t = TensorRef::with_offset(r.clone(), LayoutLayout::contiguous(&[], DTypeD::I64), 0)
        .unwrap();
    assert_eq!(t.end_bytes(), 8);
    assert!(TensorRef::with_offset(r, LayoutLayout::contiguous(& [], DTypeD::I64), 1).is_err());
}
