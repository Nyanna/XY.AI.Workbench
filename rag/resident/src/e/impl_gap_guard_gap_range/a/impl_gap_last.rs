use crate::c::gap::Gap;

impl Gap<'_> {
    /// Highest completed batch number as read.
    pub(crate) fn last(&self) -> u64 {
        self.last
    }
}
