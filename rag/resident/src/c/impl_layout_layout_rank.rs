use crate::b::layout_layout::LayoutLayout;

impl LayoutLayout {
    pub(crate) fn rank(&self) -> usize {
        self.shape.len()
    }
}
