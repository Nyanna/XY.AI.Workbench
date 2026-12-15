use crate::a::adapter_error::AdapterError;
use crate::a::lib_tensor::LibTensor;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::bytes_f32::bytes_f32;
use candle_core::Device;
use candle_core::Tensor;
use candle_core::DType;
use candle_core::Device::Cpu;

#[test]
fn owned_copy_of_scalar_and_empty() {
    let s = LibTensor::from_lib(Tensor::new(4.5f32, &Cpu).unwrap());
    let c = s.to_owned_copy().unwrap();
    assert_eq!(c.dims(), & [] as & [usize]);
    assert_eq!(bytes_f32(& c.to_host_bytes().unwrap()), vec![4.5]);
    let e = LibTensor::from_lib(
        Tensor::zeros((0, 3), DType::F32, &Cpu).unwrap(),
    );
    let c = e.to_owned_copy().unwrap();
    assert_eq!(c.dims(), & [0, 3]);
    assert!(c.to_host_bytes().unwrap().is_empty());
    c.write_from(&e).unwrap();
}
