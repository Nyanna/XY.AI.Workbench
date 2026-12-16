use crate::a::adapter_error::AdapterError;
use crate::a::d_type_d::DTypeD;
use crate::b::layout_layout::LayoutLayout;
use crate::b::region_handle::RegionHandle;
use crate::tests::fixture_or_skip::a::fixture_library_fn::fixture_library_fn::tests::region_library::regionLibrary;
use crate::e::wrap_region::a::validate_wrap::validate_wrap::validate_wrap;
use std::result::Result::Err;

#[test]
fn validate_layout_exceeds_region() {
    let layout = LayoutLayout::contiguous(&[2, 3], DTypeD::F32);
    assert_eq!(
        validate_wrap(1024, 0, & regionLibrary(0, 20), & layout),
        Err(AdapterError::LayoutExceedsRegion { required : 24, region_len : 20 })
    );
}
