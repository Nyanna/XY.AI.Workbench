use crate::c::access_region::AccessRegion;
use crate::a::d_type_d::DTypeD;
use crate::b::layout_layout::LayoutLayout;
use crate::g::materialize::a::impl_tensor_ref_end_bytes::tests::mem_backend_memory::MemBackendMemory;
use crate::d::tensor_ref::TensorRef;
use crate::b::tensor_ref_error::TensorRefError;
use crate::g::materialize::a::impl_tensor_ref_end_bytes::tests::layout::layout;
use crate::g::materialize::a::impl_tensor_ref_end_bytes::tests::region_memory::regionMemory;

#[test]
fn non_contiguous_span_uses_strides() {
    let (r, _) = regionMemory(64);
    let l = layout(&[3, 2], &[16, 4], DTypeD::F32);
    let t = TensorRef::new(r, l).unwrap();
    assert_eq!(t.end_bytes(), 40);
}
