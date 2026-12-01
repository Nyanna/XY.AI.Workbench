use crate::b::layout::Layout;
use crate::d::tensor_ref::TensorRef;

impl TensorRef {
    pub(crate) fn layout(&self) -> &Layout {
        &self.layout
    }
}
