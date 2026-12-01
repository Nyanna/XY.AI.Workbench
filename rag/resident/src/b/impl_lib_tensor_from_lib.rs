use crate::a::lib_tensor::LibTensor;
use candle_core::Tensor;

impl LibTensor {
    pub(crate) fn from_lib(t: Tensor) -> LibTensor {
        LibTensor {
            tensor: t,
            borrowed: false,
        }
    }
}
