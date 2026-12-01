use crate::a::workspace::Workspace;
use std::cmp::Ord;

impl Workspace {
    /// Returns `(front, rest)` with `front.len() <= max_len` and `front ++ rest == self`.
    pub(crate) fn split_front(self, max_len: u32) -> (Workspace, Workspace) {
        let mid = self.start + self.len().min(max_len);
        (
            Workspace {
                start: self.start,
                end: mid,
            },
            Workspace {
                start: mid,
                end: self.end,
            },
        )
    }
}
