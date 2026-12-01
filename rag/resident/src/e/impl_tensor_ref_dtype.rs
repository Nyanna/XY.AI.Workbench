use crate::a::d_type::DType;
use crate::b::layout::Layout;
use crate::d::tensor_ref::TensorRef;

impl TensorRef {
    pub(crate) fn dtype(&self) -> DType {
        self.layout.dtype()
    }
}
