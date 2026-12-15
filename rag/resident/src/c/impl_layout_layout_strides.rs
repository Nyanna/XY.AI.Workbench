use crate::b::layout_layout::LayoutLayout;

impl LayoutLayout {
    pub(crate) fn strides(&self) -> &[usize] {
        &self.strides
    }
}
