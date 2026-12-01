use crate::g::index_entry::IndexEntry;
use crate::a::index_id::IndexId;
use crate::h::residency_controller::ResidencyController;

impl ResidencyController {
    pub(crate) fn is_active(&self, id: &IndexId) -> bool {
        self.find(id).is_some_and(|e| e.backend().is_some())
    }
}
