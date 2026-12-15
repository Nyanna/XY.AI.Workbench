use crate::c::access_region::AccessRegion;
use crate::a::d_type_d::DTypeD;
use crate::b::layout_layout::LayoutLayout;
use crate::g::materialize::a::impl_tensor_ref_end_bytes::tests::mem_backend_memory::MemBackendMemory;
use crate::d::tensor_ref::TensorRef;
use crate::b::tensor_ref_error::TensorRefError;
use crate::g::materialize::a::impl_tensor_ref_end_bytes::tests::region_memory::regionMemory;
use std::clone::Clone;

#[test]
fn tensor_clone_shares_region() {
    let (r, b) = regionMemory(8);
    let t = TensorRef::new(r, LayoutLayout::contiguous(&[2], DTypeD::F32)).unwrap();
    let c = t.clone();
    assert!(c.region().same_region(t.region()));
    assert_eq!(b.calls(), 0);
}
