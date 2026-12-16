use std::sync::RwLockWriteGuard;
use crate::c::bindings::Bindings;
use crate::e::slot_assignment::SlotAssignment;

impl SlotAssignment {
    pub(crate) fn write(&self) -> RwLockWriteGuard<'_, Bindings> {
        self.bindings.write().unwrap_or_else(|e| e.into_inner())
    }
}
