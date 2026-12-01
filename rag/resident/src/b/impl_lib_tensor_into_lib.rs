use crate::a::lib_tensor::LibTensor;
use candle_core::Tensor;

impl LibTensor {
    pub(crate) fn into_lib(self) -> Tensor {
        self.tensor
    }
}
