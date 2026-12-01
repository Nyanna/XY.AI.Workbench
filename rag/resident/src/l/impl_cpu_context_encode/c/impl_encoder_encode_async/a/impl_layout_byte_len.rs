use crate::a::d_type::DType;
use crate::b::layout::Layout;

impl Layout {
    pub(crate) fn byte_len(&self) -> usize {
        self.elem_count() * self.dtype.size_in_bytes()
    }
}
