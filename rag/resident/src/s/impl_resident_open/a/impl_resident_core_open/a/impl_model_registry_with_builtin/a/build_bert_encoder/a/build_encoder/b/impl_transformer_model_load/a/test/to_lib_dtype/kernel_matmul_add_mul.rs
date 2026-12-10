use crate::a::adapter_error::AdapterError;
use crate::a::lib_tensor::LibTensor;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::bytes_f32::bytes_f32;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::cpu_f32::cpu_f32;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::run_library::runLibrary;
use std::clone::Clone;
use std::ops::Index;

#[test]
fn kernel_matmul_add_mul() {
    let a = cpu_f32(vec![1.0, 2.0, 3.0, 4.0], &[2, 2]);
    let b = cpu_f32(vec![5.0, 6.0, 7.0, 8.0], &[2, 2]);
    let out = runLibrary("matmul", &[a.clone(), b.clone()]).unwrap();
    assert_eq!(out.len(), 1);
    assert!(! out[0].is_borrowed());
    assert_eq!(
        bytes_f32(& out[0].to_host_bytes().unwrap()), vec![19.0, 22.0, 43.0, 50.0]
    );
    let out = runLibrary("add", &[a.clone(), b.clone()]).unwrap();
    assert!(! out[0].is_borrowed());
    assert_eq!(bytes_f32(& out[0].to_host_bytes().unwrap()), vec![6.0, 8.0, 10.0, 12.0]);
    let out = runLibrary("mul", &[a, b]).unwrap();
    assert!(! out[0].is_borrowed());
    assert_eq!(
        bytes_f32(& out[0].to_host_bytes().unwrap()), vec![5.0, 12.0, 21.0, 32.0]
    );
}
