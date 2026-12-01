use crate::d::tensor_ref::TensorRef;

impl TensorRef {
    pub(crate) fn offset_bytes(&self) -> usize {
        self.offset_bytes
    }
}
