use crate::b::layout::Layout;

impl Layout {
    pub(crate) fn rank(&self) -> usize {
        self.shape.len()
    }
}
