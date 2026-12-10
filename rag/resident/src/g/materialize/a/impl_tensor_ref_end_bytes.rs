use crate::d::tensor_ref::TensorRef;

impl TensorRef {
    /// Exclusive end of the bytes the tensor can reach: offset plus span.
    pub(crate) fn end_bytes(&self) -> usize {
        self.end_bytes
    }
}

#[cfg(test)]
#[path = "test/impl_tensor_ref_end_bytes.rs"]
mod tests;
