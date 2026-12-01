use crate::f::gap_context::GapContext;
use std::time::Duration;

impl GapContext<'_> {
    pub(crate) fn remaining(&self) -> Duration {
        self.budget.saturating_sub(self.start.elapsed())
    }
}
