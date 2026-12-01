use crate::d::tensor_ref::TensorRef;

impl TensorRef {
    /// Exclusive end of the bytes the tensor can reach: offset plus span.
    pub(crate) fn end_bytes(&self) -> usize {
        self.end_bytes
    }
}
