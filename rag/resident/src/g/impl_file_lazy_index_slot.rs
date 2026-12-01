use crate::f::file_lazy_index::FileLazyIndex;
use crate::e::index_slot::IndexSlot;

impl FileLazyIndex {
    pub(crate) fn slot(&self) -> &IndexSlot {
        &self.slot
    }
}
