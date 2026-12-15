use crate::c::access_region::AccessRegion;
use crate::a::d_type_d::DTypeD;
use crate::b::layout_layout::LayoutLayout;
use crate::g::materialize::a::impl_tensor_ref_end_bytes::tests::mem_backend_memory::MemBackendMemory;
use crate::d::tensor_ref::TensorRef;
use crate::b::tensor_ref_error::TensorRefError;
use crate::g::materialize::a::impl_tensor_ref_end_bytes::tests::region_memory::regionMemory;

#[test]
fn tensor_exceeding_region_is_rejected() {
    let (r, _) = regionMemory(23);
    let err = TensorRef::new(r, LayoutLayout::contiguous(&[2, 3], DTypeD::F32)).unwrap_err();
    assert_eq!(
        err, TensorRefError::ExceedsRegion { required_end : 24, region_len : 23 }
    );
}
