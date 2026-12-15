use crate::b::layout::LayoutLayout;

impl LayoutLayout {
    pub(crate) fn strides(&self) -> &[usize] {
        &self.strides
    }
}
