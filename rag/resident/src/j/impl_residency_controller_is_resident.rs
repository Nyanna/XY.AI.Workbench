use crate::a::entry_id::EntryId;
use crate::g::index_entry::IndexEntry;
use crate::a::index_id::IndexId;
use crate::e::residency_backend::ResidencyBackend;
use crate::h::residency_controller::ResidencyController;

impl ResidencyController {
    pub(crate) fn is_resident(&self, id: &IndexId, entry: EntryId) -> bool {
        self.find(id).and_then(|e| e.backend()).is_some_and(|b| b.is_resident(entry))
    }
}
