use crate::a::lib_tensor::LibTensor;
use candle_core::Tensor;

impl LibTensor {
    pub(crate) fn lib(&self) -> &Tensor {
        &self.tensor
    }
}
