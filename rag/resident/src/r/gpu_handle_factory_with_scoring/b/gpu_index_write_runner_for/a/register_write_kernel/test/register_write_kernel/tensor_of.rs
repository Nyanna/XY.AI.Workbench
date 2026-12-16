use crate::a::lib_tensor::LibTensor;

pub(crate) fn tensor_of(dtype: candle_core::DType, shape: &[usize]) -> LibTensor {
    LibTensor::from_lib(
        candle_core::Tensor::zeros(shape, dtype, &candle_core::Device::Cpu).unwrap(),
    )
}
