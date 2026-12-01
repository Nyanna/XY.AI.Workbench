use crate::a::adapter_error::AdapterError;
use crate::a::d_type::DType;
use crate::b::layout::Layout;
use crate::a::layout_error::LayoutError;
use crate::b::region_handle::RegionHandle;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::region_library::regionLibrary;
use crate::k::impl_gpu_backend_gpu_wrap_tensor::a::wrap_region::a::validate_wrap::validate_wrap::validate_wrap;
use std::result::Result::Err;
use std::result::Result::Ok;

#[test]
fn validate_empty_layout_only_checks_bounds() {
    let empty = Layout::contiguous(&[0, 3], DType::F32);
    assert_eq!(validate_wrap(64, 3, & regionLibrary(64, 0), & empty), Ok(()));
    assert_eq!(validate_wrap(64, 3, & regionLibrary(5, 0), & empty), Ok(()));
    assert_eq!(
        validate_wrap(64, 0, & regionLibrary(65, 0), & empty), Err(AdapterError::OutOfBounds {
        offset : 65, len : 0, block_len : 64 })
    );
    let huge_empty = Layout::new(
            vec![usize::MAX, usize::MAX, 0],
            vec![0, 0, 0],
            DType::F32,
        )
        .unwrap();
    assert_eq!(validate_wrap(64, 0, & regionLibrary(0, 0), & huge_empty), Ok(()));
}
