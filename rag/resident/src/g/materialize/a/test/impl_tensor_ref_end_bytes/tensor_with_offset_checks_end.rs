use crate::c::access_region::AccessRegion;
use crate::a::d_type_d::DTypeD;
use crate::b::layout_layout::LayoutLayout;
use crate::g::materialize::a::impl_tensor_ref_end_bytes::tests::mem_backend_memory::MemBackendMemory;
use crate::d::tensor_ref::TensorRef;
use crate::b::tensor_ref_error::TensorRefError;
use crate::g::materialize::a::impl_tensor_ref_end_bytes::tests::region_memory::regionMemory;
use std::clone::Clone;

#[test]
fn tensor_with_offset_checks_end() {
    let (r, _) = regionMemory(32);
    let l = LayoutLayout::contiguous(&[2, 3], DTypeD::F32);
    let t = TensorRef::with_offset(r.clone(), l.clone(), 8).unwrap();
    assert_eq!(t.offset_bytes(), 8);
    assert_eq!(t.end_bytes(), 32);
    assert_eq!(
        TensorRef::with_offset(r, l, 9).unwrap_err(), TensorRefError::ExceedsRegion {
        required_end : 33, region_len : 32 }
    );
}
