use crate::a::adapter_error::AdapterError;
use crate::a::d_type::DTypeD;
use crate::b::layout::LayoutLayout;
use crate::a::layout_error::LayoutError;
use crate::b::region_handle::RegionHandle;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::region_library::regionLibrary;
use crate::e::wrap_region::a::validate_wrap::validate_wrap::validate_wrap;
use std::result::Result::Err;

#[test]
fn validate_not_contiguous() {
    let layout = LayoutLayout::new(vec![2, 3], vec![4, 8], DTypeD::F32).unwrap();
    assert_eq!(
        validate_wrap(1024, 0, & regionLibrary(0, 64), & layout),
        Err(AdapterError::NotContiguous)
    );
}
