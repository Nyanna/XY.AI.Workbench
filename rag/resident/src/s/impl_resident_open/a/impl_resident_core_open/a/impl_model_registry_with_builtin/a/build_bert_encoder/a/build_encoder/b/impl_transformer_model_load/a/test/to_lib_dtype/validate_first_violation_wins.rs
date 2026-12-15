use crate::a::adapter_error::AdapterError;
use crate::a::d_type::DTypeD;
use crate::b::layout::LayoutLayout;
use crate::a::layout_error::LayoutError;
use crate::b::region_handle::RegionHandle;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::region_library::regionLibrary;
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
