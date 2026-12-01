use crate::a::workspace::Workspace;
use std::ops::Range;

impl Workspace {
    pub(crate) fn range(&self) -> Range<u32> {
        self.start..self.end
    }
}
