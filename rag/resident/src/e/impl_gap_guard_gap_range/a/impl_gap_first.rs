use crate::c::gap::Gap;

impl Gap<'_> {
    /// Lowest unacked batch number.
    pub(crate) fn first(&self) -> u64 {
        self.first
    }
}
