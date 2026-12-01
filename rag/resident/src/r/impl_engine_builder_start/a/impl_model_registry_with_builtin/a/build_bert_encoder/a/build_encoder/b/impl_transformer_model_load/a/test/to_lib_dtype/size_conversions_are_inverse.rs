#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::all_dtypes::ALL_DTYPES;
use crate::a::adapter_error::AdapterError;
use crate::a::d_type::DType;
use crate::c::bytes_to_elems::bytes_to_elems;
use crate::k::impl_gpu_backend_gpu_wrap_tensor::a::wrap_region::a::validate_wrap::a::elems_to_bytes::elems_to_bytes;
use std::result::Result::Ok;

#[test]
fn size_conversions_are_inverse() {
    for d in ALL_DTYPES {
        for elems in [0u64, 1, 2, 17, 1 << 40] {
            let bytes = elems_to_bytes(d, elems).unwrap();
            assert_eq!(bytes_to_elems(d, bytes), Ok(elems));
        }
    }
}
