use crate::a::adapter_error::AdapterError;
use crate::a::d_type::DType;
use crate::a::lib_tensor::LibTensor;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::cpu_f32::cpu_f32;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::f32_bytes_library::f32_bytesLibrary;
use std::clone::Clone;
use std::result::Result::Ok;

#[test]
fn from_lib_is_owned_and_reports_metadata() {
    let t = cpu_f32(vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0], &[2, 3]);
    assert!(! t.is_borrowed());
    assert_eq!(t.dims(), & [2, 3]);
    assert_eq!(t.dtype(), Ok(DType::F32));
    assert_eq!(t.to_host_bytes().unwrap(), f32_bytesLibrary(& [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]));
    let lib = t.clone().into_lib();
    assert_eq!(lib.dims(), & [2, 3]);
    assert_eq!(t.lib().dims(), & [2, 3]);
}
