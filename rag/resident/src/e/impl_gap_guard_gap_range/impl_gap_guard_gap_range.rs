use crate::c::gap::Gap;
use crate::d::gap_guard::GapGuard;

impl<'g> GapGuard<'g> {
    /// `(first, last)` of the gap.
    pub(crate) fn gap_range(&self) -> (u64, u64) {
        (self.gap.first(), self.gap.last())
    }
}
