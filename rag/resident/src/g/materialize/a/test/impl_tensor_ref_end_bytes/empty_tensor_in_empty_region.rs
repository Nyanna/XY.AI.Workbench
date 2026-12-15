use crate::c::access_region::AccessRegion;
use crate::a::d_type_d::DTypeD;
use crate::b::layout_layout::LayoutLayout;
use crate::g::materialize::a::impl_tensor_ref_end_bytes::tests::mem_backend_memory::MemBackendMemory;
use crate::d::tensor_ref::TensorRef;
use crate::b::tensor_ref_error::TensorRefError;
use crate::g::materialize::a::impl_tensor_ref_end_bytes::tests::region_memory::regionMemory;

#[test]
fn empty_tensor_in_empty_region() {
    let (r, _) = regionMemory(0);
    let t = TensorRef::new(r, LayoutLayout::contiguous(&[0], DTypeD::U8)).unwrap();
    assert_eq!(t.end_bytes(), 0);
}
