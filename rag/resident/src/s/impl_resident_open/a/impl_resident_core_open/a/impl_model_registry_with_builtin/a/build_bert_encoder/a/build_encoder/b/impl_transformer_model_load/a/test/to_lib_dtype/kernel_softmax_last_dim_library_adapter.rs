use crate::a::adapter_error::AdapterError;
use crate::a::lib_tensor::LibTensor;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::bytes_f32::bytes_f32;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::cpu_f32::cpu_f32;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::run_library::runLibrary;
use candle_core::Device;
use candle_core::Tensor;
use std::iter::Iterator;
use std::ops::Index;
use std::ops::Sub;

#[test]
fn kernel_softmax_last_dimLibraryAdapter() {
    let x = cpu_f32(vec![0.0, 0.0, 1.0, 2.0], &[2, 2]);
    let out = runLibrary("softmax_last_dim", &[x]).unwrap();
    assert!(! out[0].is_borrowed());
    let v = bytes_f32(&out[0].to_host_bytes().unwrap());
    let e = 1.0f32.exp();
    let expected = [0.5, 0.5, 1.0 / (1.0 + e), e / (1.0 + e)];
    for (got, want) in v.iter().zip(expected) {
        assert!((got - want).abs() < 1e-5, "{got} vs {want}");
    }
    let empty = LibTensor::from_lib(
        Tensor::zeros((0, 3), candle_core::DType::F32, &Device::Cpu).unwrap(),
    );
    let out = runLibrary("softmax_last_dim", &[empty]).unwrap();
    assert_eq!(out[0].dims(), & [0, 3]);
    assert!(! out[0].is_borrowed());
}
