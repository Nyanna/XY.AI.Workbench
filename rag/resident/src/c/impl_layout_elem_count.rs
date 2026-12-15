use crate::b::layout::LayoutLayout;
use std::iter::Iterator;

impl LayoutLayout {
    pub(crate) fn elem_count(&self) -> usize {
        self.shape.iter().product()
    }
}
