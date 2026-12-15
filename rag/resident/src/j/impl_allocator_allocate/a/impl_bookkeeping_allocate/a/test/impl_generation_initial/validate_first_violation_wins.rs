use crate::a::adapter_error::AdapterError;
use crate::a::d_type_d::DTypeD;
use crate::a::layout_error::LayoutError;
use crate::b::layout_layout::LayoutLayout;
use crate::b::region_handle::RegionHandle;
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::a::impl_generation_initial::tests::region_library::regionLibrary;
use crate::e::wrap_region::a::validate_wrap::validate_wrap::validate_wrap;
use std::result::Result::Err;

#[test]
fn validate_first_violation_wins() {
    let strided = LayoutLayout::new(vec![2, 3], vec![4, 8], DTypeD::F32).unwrap();
    assert!(
        matches!(validate_wrap(8, 2, & regionLibrary(0, 24), & strided),
        Err(AdapterError::OutOfBounds { .. }))
    );
    assert_eq!(
        validate_wrap(1024, 2, & regionLibrary(0, 4), & strided),
        Err(AdapterError::NotContiguous)
    );
    let layout = LayoutLayout::contiguous(&[2, 3], DTypeD::F32);
    assert!(
        matches!(validate_wrap(1024, 2, & regionLibrary(0, 4), & layout),
        Err(AdapterError::LayoutExceedsRegion { .. }))
    );
}
