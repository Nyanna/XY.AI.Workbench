use crate::a::adapter_error::AdapterError;
use crate::a::d_type::DTypeD;
use crate::b::layout::LayoutLayout;
use crate::b::region_handle::RegionHandle;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::region_library::regionLibrary;
use crate::e::wrap_region::a::validate_wrap::validate_wrap::validate_wrap;
use std::result::Result::Ok;

#[test]
fn validate_accepts_exact_and_larger_region() {
    let layout = LayoutLayout::contiguous(&[2, 3], DTypeD::F32);
    assert_eq!(validate_wrap(1024, 256, & regionLibrary(16, 24), & layout), Ok(()));
    assert_eq!(validate_wrap(1024, 256, & regionLibrary(16, 64), & layout), Ok(()));
    assert_eq!(validate_wrap(40, 0, & regionLibrary(16, 24), & layout), Ok(()));
}
