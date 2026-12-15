use crate::b::layout::LayoutLayout;

impl LayoutLayout {
    pub(crate) fn rank(&self) -> usize {
        self.shape.len()
    }
}
