use crate::a::adapter_error::AdapterError;
use crate::a::lib_tensor::LibTensor;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::bytes_f32::bytes_f32;
use candle_core::Device;
use candle_core::Tensor;
use candle_core::Device::Cpu;

#[test]
fn owned_copy_of_offset_view_and_transpose() {
    let base = Tensor::from_vec(vec![0f32, 1.0, 2.0, 3.0, 4.0, 5.0], 6, &Cpu)
        .unwrap();
    let view = LibTensor::from_lib(base.narrow(0, 2, 3).unwrap());
    let c = view.to_owned_copy().unwrap();
    assert_eq!(bytes_f32(& c.to_host_bytes().unwrap()), vec![2.0, 3.0, 4.0]);
    let m = Tensor::from_vec(vec![1f32, 2.0, 3.0, 4.0, 5.0, 6.0], &[2, 3], &Cpu)
        .unwrap();
    let t = LibTensor::from_lib(m.t().unwrap());
    let c = t.to_owned_copy().unwrap();
    assert_eq!(c.dims(), & [3, 2]);
    assert_eq!(
        bytes_f32(& c.to_host_bytes().unwrap()), vec![1.0, 4.0, 2.0, 5.0, 3.0, 6.0]
    );
}
