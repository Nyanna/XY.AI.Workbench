use crate::a::adapter_error::AdapterError;
use crate::a::d_type_d::DTypeD;
use crate::b::layout_layout::LayoutLayout;
use crate::b::region_handle::RegionHandle;
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::a::impl_generation_initial::tests::region_library::regionLibrary;
use crate::e::wrap_region::a::validate_wrap::validate_wrap::validate_wrap;
use std::result::Result::Err;
use std::result::Result::Ok;

#[test]
fn validate_misaligned() {
    let layout = LayoutLayout::contiguous(&[2], DTypeD::F32);
    assert_eq!(
        validate_wrap(1024, 4, & regionLibrary(2, 8), & layout), Err(AdapterError::Misaligned {
        addr : 6, align : 4 })
    );
    assert_eq!(
        validate_wrap(1024, 2, & regionLibrary(4, 8), & layout), Err(AdapterError::Misaligned {
        addr : 6, align : 4 })
    );
    let bytes = LayoutLayout::contiguous(&[3], DTypeD::U8);
    assert_eq!(validate_wrap(1024, 1, & regionLibrary(1, 3), & bytes), Ok(()));
}
