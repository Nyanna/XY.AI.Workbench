use crate::b::layout::Layout;

impl Layout {
    pub(crate) fn strides(&self) -> &[usize] {
        &self.strides
    }
}
