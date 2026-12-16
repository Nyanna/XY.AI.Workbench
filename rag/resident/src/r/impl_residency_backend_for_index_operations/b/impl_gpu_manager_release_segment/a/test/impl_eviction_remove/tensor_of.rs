use crate::a::lib_tensor::LibTensor;
use candle_core::DType;
use candle_core::Device::Cpu;
use candle_core::Tensor;

pub(crate) fn tensor_of(dtype: DType, shape: &[usize]) -> LibTensor {
    LibTensor::from_lib(
        Tensor::zeros(shape, dtype, &Cpu).unwrap(),
    )
}
