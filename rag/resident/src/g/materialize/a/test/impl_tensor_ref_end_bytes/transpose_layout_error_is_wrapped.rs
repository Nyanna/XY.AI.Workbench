use crate::c::access_region::AccessRegion;
use crate::a::d_type_d::DTypeD;
use crate::a::layout_error::LayoutError;
use crate::b::layout_layout::LayoutLayout;
use crate::g::materialize::a::impl_tensor_ref_end_bytes::tests::mem_backend_memory::MemBackendMemory;
use crate::d::tensor_ref::TensorRef;
use crate::b::tensor_ref_error::TensorRefError;
use crate::g::materialize::a::impl_tensor_ref_end_bytes::tests::region_memory::regionMemory;

#[test]
fn transpose_layout_error_is_wrapped() {
    let (r, _) = regionMemory(64);
    let t = TensorRef::new(r, LayoutLayout::contiguous(&[2, 3], DTypeD::F32)).unwrap();
    assert_eq!(
        t.transpose(0, 2).unwrap_err(), TensorRefError::Layout(LayoutError::DimOutOfRange
        { dim : 2, rank : 2 })
    );
}
