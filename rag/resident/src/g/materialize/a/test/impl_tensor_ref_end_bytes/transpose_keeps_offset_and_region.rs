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
fn transpose_keeps_offset_and_region() {
    let (r, _) = regionMemory(64);
    let t = TensorRef::with_offset(r.clone(), Layout::contiguous(&[2, 3], DType::F32), 8)
        .unwrap();
    let tt = t.transpose(0, 1).unwrap();
    assert_eq!(tt.layout().shape(), & [3, 2]);
    assert_eq!(tt.layout().strides(), & [4, 12]);
    assert_eq!(tt.offset_bytes(), 8);
    assert_eq!(tt.end_bytes(), t.end_bytes());
    assert!(tt.region().same_region(& r));
}
