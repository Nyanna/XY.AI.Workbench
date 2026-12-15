use crate::a::d_type_d::DTypeD;
use crate::b::layout_layout::LayoutLayout;

impl LayoutLayout {
    pub(crate) fn byte_len(&self) -> usize {
        self.elem_count() * self.dtype.size_in_bytes()
    }
}

#[cfg(test)]
#[path = "test/impl_layout_layout_byte_len.rs"]
mod tests;
