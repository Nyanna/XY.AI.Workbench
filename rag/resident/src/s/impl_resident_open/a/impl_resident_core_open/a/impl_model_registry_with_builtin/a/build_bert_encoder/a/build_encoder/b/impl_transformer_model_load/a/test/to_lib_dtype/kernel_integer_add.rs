use crate::a::adapter_error::AdapterError;
use crate::a::lib_tensor::LibTensor;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::cpu_u32::cpu_u32;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::run_library::runLibrary;
use std::iter::Iterator;
use std::ops::Index;
use std::vec::Vec;

#[test]
fn kernel_integer_add() {
    let out = runLibrary("add", &[cpu_u32(vec![1, 2], &[2]), cpu_u32(vec![3, 4], &[2])])
        .unwrap();
    let expected: Vec<u8> = [4u32, 6].iter().flat_map(|x| x.to_ne_bytes()).collect();
    assert_eq!(out[0].to_host_bytes().unwrap(), expected);
}
