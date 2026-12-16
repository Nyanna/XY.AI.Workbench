use crate::a::adapter_error::AdapterError;
use crate::a::d_type_d::DTypeD;
use crate::a::layout_error::LayoutError;
use crate::b::layout_layout::LayoutLayout;
use crate::b::region_handle::RegionHandle;
use crate::tests::fixture_or_skip::a::fixture_library_fn::fixture_library_fn::tests::region_library::regionLibrary;
use crate::e::wrap_region::a::validate_wrap::validate_wrap::validate_wrap;
use std::result::Result::Err;

#[test]
fn validate_shape_overflow() {
    let layout = LayoutLayout::new(vec![usize::MAX, 4], vec![4, 1], DTypeD::U8).unwrap();
    assert_eq!(
        validate_wrap(1024, 0, & regionLibrary(0, 8), & layout), Err(AdapterError::Overflow)
    );
}
