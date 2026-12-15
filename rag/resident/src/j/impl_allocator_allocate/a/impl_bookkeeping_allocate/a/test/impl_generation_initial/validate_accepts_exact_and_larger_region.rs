use crate::a::adapter_error::AdapterError;
use crate::a::d_type_d::DTypeD;
use crate::b::layout_layout::LayoutLayout;
use crate::b::region_handle::RegionHandle;
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::a::impl_generation_initial::tests::region_library::regionLibrary;
use crate::e::wrap_region::a::validate_wrap::validate_wrap::validate_wrap;
use std::result::Result::Ok;

#[test]
fn validate_accepts_exact_and_larger_region() {
    let layout = LayoutLayout::contiguous(&[2, 3], DTypeD::F32);
    assert_eq!(validate_wrap(1024, 256, & regionLibrary(16, 24), & layout), Ok(()));
    assert_eq!(validate_wrap(1024, 256, & regionLibrary(16, 64), & layout), Ok(()));
    assert_eq!(validate_wrap(40, 0, & regionLibrary(16, 24), & layout), Ok(()));
}
