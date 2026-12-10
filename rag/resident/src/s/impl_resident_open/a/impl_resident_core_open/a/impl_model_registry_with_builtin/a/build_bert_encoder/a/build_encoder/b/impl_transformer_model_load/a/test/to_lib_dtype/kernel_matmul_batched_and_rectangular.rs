use crate::a::adapter_error::AdapterError;
use crate::a::lib_tensor::LibTensor;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::bytes_f32::bytes_f32;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::cpu_f32::cpu_f32;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::run_library::runLibrary;
use std::iter::Iterator;
use std::ops::Index;

#[test]
fn kernel_matmul_batched_and_rectangular() {
    let a = cpu_f32((0..12).map(|x| x as f32).collect(), &[2, 2, 3]);
    let b = cpu_f32(vec![1.0; 12], &[2, 3, 2]);
    let out = runLibrary("matmul", &[a, b]).unwrap();
    assert_eq!(out[0].dims(), & [2, 2, 2]);
    assert_eq!(
        bytes_f32(& out[0].to_host_bytes().unwrap()), vec![3.0, 3.0, 12.0, 12.0, 21.0,
        21.0, 30.0, 30.0]
    );
}
