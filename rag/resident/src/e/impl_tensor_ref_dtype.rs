use crate::a::d_type_d::DTypeD;
use crate::b::layout_layout::LayoutLayout;
use crate::d::tensor_ref::TensorRef;

impl TensorRef {
    pub(crate) fn dtype(&self) -> DTypeD {
        self.layout.dtype()
    }
}
