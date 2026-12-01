use crate::c::gap::Gap;

impl Gap<'_> {
    /// Number of batches in the gap, always at least 1.
    pub(crate) fn len(&self) -> u64 {
        self.last - self.first + 1
    }
}
