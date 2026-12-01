use crate::a::lib_tensor::LibTensor;

impl LibTensor {
    pub(crate) fn dims(&self) -> &[usize] {
        self.tensor.dims()
    }
}
