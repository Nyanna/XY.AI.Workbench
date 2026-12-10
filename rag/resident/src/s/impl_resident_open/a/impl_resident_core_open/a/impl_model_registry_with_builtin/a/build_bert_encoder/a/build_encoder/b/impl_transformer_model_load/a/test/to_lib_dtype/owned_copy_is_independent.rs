use crate::a::adapter_error::AdapterError;
use crate::a::lib_tensor::LibTensor;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::bytes_f32::bytes_f32;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::cpu_f32::cpu_f32;

#[test]
fn owned_copy_is_independent() {
    let a = cpu_f32(vec![1.0, 2.0, 3.0, 4.0], &[2, 2]);
    let c = a.to_owned_copy().unwrap();
    assert!(! c.is_borrowed());
    assert_eq!(c.to_host_bytes().unwrap(), a.to_host_bytes().unwrap());
    c.write_from(&cpu_f32(vec![9.0; 4], &[2, 2])).unwrap();
    assert_eq!(bytes_f32(& a.to_host_bytes().unwrap()), vec![1.0, 2.0, 3.0, 4.0]);
    assert_eq!(bytes_f32(& c.to_host_bytes().unwrap()), vec![9.0; 4]);
}
