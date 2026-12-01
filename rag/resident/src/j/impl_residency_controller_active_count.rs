use crate::g::index_entry::IndexEntry;
use crate::h::residency_controller::ResidencyController;
use std::iter::Iterator;

impl ResidencyController {
    pub(crate) fn active_count(&self) -> usize {
        self.entries().iter().filter(|e| e.backend().is_some()).count()
    }
}
