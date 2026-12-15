use crate::b::layout_layout::LayoutLayout;
use crate::d::tensor_ref::TensorRef;

impl TensorRef {
    pub(crate) fn layout(&self) -> &LayoutLayout {
        &self.layout
    }
}
