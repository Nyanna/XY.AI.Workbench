use crate::c::bindings::Bindings;
use crate::e::slot_assignment::SlotAssignment;

impl SlotAssignment {
    pub(crate) fn read(&self) -> std::sync::RwLockReadGuard<'_, Bindings> {
        self.bindings.read().unwrap_or_else(|e| e.into_inner())
    }
}
