use crate::b::layout::Layout;

impl Layout {
    pub(crate) fn shape(&self) -> &[usize] {
        &self.shape
    }
}
