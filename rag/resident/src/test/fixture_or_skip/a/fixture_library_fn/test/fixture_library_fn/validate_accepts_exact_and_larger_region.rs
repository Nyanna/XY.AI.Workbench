use crate::a::adapter_error::AdapterError;
use crate::a::d_type_d::DTypeD;
use crate::b::layout_layout::LayoutLayout;
use crate::b::region_handle::RegionHandle;
use crate::tests::fixture_or_skip::a::fixture_library_fn::fixture_library_fn::tests::region_library::regionLibrary;
use crate::e::wrap_region::a::validate_wrap::validate_wrap::validate_wrap;
use std::result::Result::Ok;

#[test]
fn validate_accepts_exact_and_larger_region() {
    let layout = LayoutLayout::contiguous(&[2, 3], DTypeD::F32);
    assert_eq!(validate_wrap(1024, 256, & regionLibrary(16, 24), & layout), Ok(()));
    assert_eq!(validate_wrap(1024, 256, & regionLibrary(16, 64), & layout), Ok(()));
    assert_eq!(validate_wrap(40, 0, & regionLibrary(16, 24), & layout), Ok(()));
}
