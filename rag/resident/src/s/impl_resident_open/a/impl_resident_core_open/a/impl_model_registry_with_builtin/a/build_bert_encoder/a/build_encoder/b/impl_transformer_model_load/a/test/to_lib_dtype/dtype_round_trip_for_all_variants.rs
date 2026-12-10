#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::all_dtypes::ALL_DTYPES;
use crate::a::adapter_error::AdapterError;
use crate::a::d_type::DType;
use crate::b::from_lib_dtype::from_lib_dtype;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::to_lib_dtype;
use std::result::Result::Ok;

#[test]
fn dtype_round_trip_for_all_variants() {
    for d in ALL_DTYPES {
        assert_eq!(from_lib_dtype(to_lib_dtype(d)), Ok(d));
    }
    assert_eq!(to_lib_dtype(DType::F32), candle_core::DType::F32);
    assert_eq!(to_lib_dtype(DType::I64), candle_core::DType::I64);
    assert_eq!(to_lib_dtype(DType::BF16), candle_core::DType::BF16);
}
