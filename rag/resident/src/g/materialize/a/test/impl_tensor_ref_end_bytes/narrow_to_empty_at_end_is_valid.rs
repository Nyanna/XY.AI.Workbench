use crate::c::access_region::AccessRegion;
use crate::a::d_type_d::DTypeD;
use crate::b::layout_layout::LayoutLayout;
use crate::g::materialize::a::impl_tensor_ref_end_bytes::tests::mem_backend_memory::MemBackendMemory;
use crate::d::tensor_ref::TensorRef;
use crate::b::tensor_ref_error::TensorRefError;
use crate::g::materialize::a::impl_tensor_ref_end_bytes::tests::region_memory::regionMemory;

#[test]
fn narrow_to_empty_at_end_is_valid() {
    let (r, _) = regionMemory(48);
    let t = TensorRef::new(r, LayoutLayout::contiguous(&[4, 3], DTypeD::F32)).unwrap();
    let n = t.narrow(0, 4, 0).unwrap();
    assert_eq!(n.offset_bytes(), 48);
    assert_eq!(n.end_bytes(), 48);
}
