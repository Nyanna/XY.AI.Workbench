use crate::a::lib_tensor::LibTensor;

impl LibTensor {
    pub(crate) fn is_borrowed(&self) -> bool {
        self.borrowed
    }
}
