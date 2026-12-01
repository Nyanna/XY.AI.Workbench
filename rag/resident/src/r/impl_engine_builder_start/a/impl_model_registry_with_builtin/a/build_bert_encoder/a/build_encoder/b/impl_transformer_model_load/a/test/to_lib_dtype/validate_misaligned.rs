use crate::a::adapter_error::AdapterError;
use crate::a::d_type::DType;
use crate::b::layout::Layout;
use crate::b::region_handle::RegionHandle;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::region_library::regionLibrary;
use crate::k::impl_gpu_backend_gpu_wrap_tensor::a::wrap_region::a::validate_wrap::validate_wrap::validate_wrap;
use std::result::Result::Err;
use std::result::Result::Ok;

#[test]
fn validate_misaligned() {
    let layout = Layout::contiguous(&[2], DType::F32);
    assert_eq!(
        validate_wrap(1024, 4, & regionLibrary(2, 8), & layout), Err(AdapterError::Misaligned {
        addr : 6, align : 4 })
    );
    assert_eq!(
        validate_wrap(1024, 2, & regionLibrary(4, 8), & layout), Err(AdapterError::Misaligned {
        addr : 6, align : 4 })
    );
    let bytes = Layout::contiguous(&[3], DType::U8);
    assert_eq!(validate_wrap(1024, 1, & regionLibrary(1, 3), & bytes), Ok(()));
}
