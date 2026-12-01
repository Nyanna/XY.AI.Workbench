use crate::a::budget::Budget;

impl Budget {
    /// `free - generation_reserve`, never negative.
    pub(crate) fn usable(&self) -> u64 {
        self.free.saturating_sub(self.generation_reserve)
    }
}
