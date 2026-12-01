use crate::a::d_type::DType;
use crate::b::layout::Layout;

impl Layout {
    pub(crate) fn dtype(&self) -> DType {
        self.dtype
    }
}
