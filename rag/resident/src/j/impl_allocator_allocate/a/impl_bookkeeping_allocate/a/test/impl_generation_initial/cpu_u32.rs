use crate::a::lib_tensor::LibTensor;
use candle_core::Device::Cpu;
use candle_core::Tensor;
use std::vec::Vec;

pub(crate) fn cpu_u32(v: Vec<u32>, shape: &[usize]) -> LibTensor {
    LibTensor::from_lib(Tensor::from_vec(v, shape, &Cpu).unwrap())
}
