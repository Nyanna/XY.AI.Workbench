use crate::b::layout::Layout;
use std::iter::Iterator;

impl Layout {
    pub(crate) fn elem_count(&self) -> usize {
        self.shape.iter().product()
    }
}
