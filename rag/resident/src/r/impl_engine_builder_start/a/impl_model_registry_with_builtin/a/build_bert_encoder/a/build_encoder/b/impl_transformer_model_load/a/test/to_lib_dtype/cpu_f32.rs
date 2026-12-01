use crate::a::lib_tensor::LibTensor;
use candle_core::Device;
use candle_core::Tensor;
use std::vec::Vec;

pub(crate) fn cpu_f32(v: Vec<f32>, shape: &[usize]) -> LibTensor {
    LibTensor::from_lib(Tensor::from_vec(v, shape, &Device::Cpu).unwrap())
}
