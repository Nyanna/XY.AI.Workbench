use crate::c::access_region::AccessRegion;
use crate::a::d_type_d::DTypeD;
use crate::b::layout_layout::LayoutLayout;
use crate::g::materialize::a::impl_tensor_ref_end_bytes::tests::mem_backend_memory::MemBackendMemory;
use crate::d::tensor_ref::TensorRef;
use crate::b::tensor_ref_error::TensorRefError;
use crate::g::materialize::a::impl_tensor_ref_end_bytes::tests::region_memory::regionMemory;
use std::clone::Clone;

#[test]
fn tensor_new_contiguous_fits_exactly() {
    let (r, _) = regionMemory(24);
    let t = TensorRef::new(r.clone(), LayoutLayout::contiguous(&[2, 3], DTypeD::F32)).unwrap();
    assert_eq!(t.offset_bytes(), 0);
    assert_eq!(t.end_bytes(), 24);
    assert_eq!(t.dtype(), DTypeD::F32);
    assert_eq!(t.layout().shape(), & [2, 3]);
    assert!(t.region().same_region(& r));
}
