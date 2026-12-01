use crate::g::iteration_outcome::IterationOutcome;

impl IterationOutcome {
    pub(crate) fn progress(&self) -> bool {
        self.claimed > 0
    }
}

#[cfg(test)]
#[path = "test/impl_iteration_outcome_progress.rs"]
mod tests;
