use crate::b::layout_layout::LayoutLayout;

impl LayoutLayout {
    pub(crate) fn shape(&self) -> &[usize] {
        &self.shape
    }
}
