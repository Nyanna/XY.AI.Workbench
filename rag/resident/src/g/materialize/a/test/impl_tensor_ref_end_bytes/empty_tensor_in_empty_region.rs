use crate::c::access_region::AccessRegion;
use crate::a::d_type::DType;
use crate::b::layout::Layout;
#[cfg(test)]
use crate::g::materialize::a::impl_tensor_ref_end_bytes::tests::mem_backend_memory::MemBackendMemory;
use crate::d::tensor_ref::TensorRef;
use crate::b::tensor_ref_error::TensorRefError;
#[cfg(test)]
use crate::g::materialize::a::impl_tensor_ref_end_bytes::tests::region_memory::regionMemory;

#[test]
fn empty_tensor_in_empty_region() {
    let (r, _) = regionMemory(0);
    let t = TensorRef::new(r, Layout::contiguous(&[0], DType::U8)).unwrap();
    assert_eq!(t.end_bytes(), 0);
}
