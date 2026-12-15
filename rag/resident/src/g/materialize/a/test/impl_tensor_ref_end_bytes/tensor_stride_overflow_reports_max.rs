use crate::c::access_region::AccessRegion;
use crate::a::d_type_d::DTypeD;
use crate::b::layout_layout::LayoutLayout;
use crate::g::materialize::a::impl_tensor_ref_end_bytes::tests::mem_backend_memory::MemBackendMemory;
use crate::d::tensor_ref::TensorRef;
use crate::b::tensor_ref_error::TensorRefError;
use crate::g::materialize::a::impl_tensor_ref_end_bytes::tests::layout::layout;
use crate::g::materialize::a::impl_tensor_ref_end_bytes::tests::region_memory::regionMemory;

#[test]
fn tensor_stride_overflow_reports_max() {
    let (r, _) = regionMemory(32);
    let l = layout(&[usize::MAX, 2], &[usize::MAX, 1], DTypeD::U8);
    let err = TensorRef::new(r, l).unwrap_err();
    assert_eq!(
        err, TensorRefError::ExceedsRegion { required_end : usize::MAX, region_len : 32 }
    );
}
