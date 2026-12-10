use crate::g::iteration_outcome::IterationOutcome;

impl IterationOutcome {
    pub(crate) fn progress(&self) -> bool {
        self.claimed > 0
    }
}
