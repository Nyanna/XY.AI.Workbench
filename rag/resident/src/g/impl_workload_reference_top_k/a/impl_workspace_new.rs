use crate::a::workspace::Workspace;
use std::cmp::Ord;

impl Workspace {
    pub(crate) fn new(start: u32, end: u32) -> Workspace {
        Workspace {
            start,
            end: end.max(start),
        }
    }
}

#[cfg(test)]
#[path = "test/impl_workspace_new.rs"]
mod tests;
