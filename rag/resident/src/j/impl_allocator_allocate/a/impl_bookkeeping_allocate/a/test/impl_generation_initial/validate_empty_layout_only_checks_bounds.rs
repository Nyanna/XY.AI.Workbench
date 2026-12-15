use crate::a::adapter_error::AdapterError;
use crate::a::d_type_d::DTypeD;
use crate::a::layout_error::LayoutError;
use crate::b::layout_layout::LayoutLayout;
use crate::b::region_handle::RegionHandle;
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::a::impl_generation_initial::tests::region_library::regionLibrary;
use crate::e::wrap_region::a::validate_wrap::validate_wrap::validate_wrap;
use std::result::Result::Err;
use std::result::Result::Ok;

#[test]
fn validate_empty_layout_only_checks_bounds() {
    let empty = LayoutLayout::contiguous(&[0, 3], DTypeD::F32);
    assert_eq!(validate_wrap(64, 3, & regionLibrary(64, 0), & empty), Ok(()));
    assert_eq!(validate_wrap(64, 3, & regionLibrary(5, 0), & empty), Ok(()));
    assert_eq!(
        validate_wrap(64, 0, & regionLibrary(65, 0), & empty), Err(AdapterError::OutOfBounds {
        offset : 65, len : 0, block_len : 64 })
    );
    let huge_empty = LayoutLayout::new(
        vec![usize::MAX, usize::MAX, 0],
        vec![0, 0, 0],
        DTypeD::F32,
        )
        .unwrap();
    assert_eq!(validate_wrap(64, 0, & regionLibrary(0, 0), & huge_empty), Ok(()));
}
