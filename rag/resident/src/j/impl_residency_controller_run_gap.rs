use crate::g::index_entry::IndexEntry;
use crate::e::residency_backend::ResidencyBackend;
use crate::h::residency_controller::ResidencyController;
use std::iter::Iterator;

impl ResidencyController {
    pub(crate) fn run_gap(&self) -> usize {
        self.entries()
            .iter()
            .filter_map(|entry| entry.backend())
            .fold(0usize, |sum, backend| sum.saturating_add(backend.run_gap()))
    }
}
