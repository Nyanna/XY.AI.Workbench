use crate::a::adapter_error::AdapterError;
use crate::a::lib_tensor::LibTensor;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::bytes_f32::bytes_f32;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::cpu_f32::cpu_f32;
use candle_core::Device;
use candle_core::Tensor;

#[test]
fn write_from_touches_only_the_view() {
    let base = Tensor::from_vec(vec![0f32, 1.0, 2.0, 3.0, 4.0, 5.0], 6, &Device::Cpu)
        .unwrap();
    let view = LibTensor::from_lib(base.narrow(0, 2, 2).unwrap());
    view.write_from(&cpu_f32(vec![20.0, 30.0], &[2])).unwrap();
    let all = LibTensor::from_lib(base);
    assert_eq!(
        bytes_f32(& all.to_host_bytes().unwrap()), vec![0.0, 1.0, 20.0, 30.0, 4.0, 5.0]
    );
}
