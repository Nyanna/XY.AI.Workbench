use crate::d::update_queue::UpdateQueue;
use crate::c::warning::Warning;
use std::sync::MutexGuard;
use std::vec::Vec;

impl UpdateQueue {
    pub(crate) fn lock_warnings(&self) -> MutexGuard<'_, Vec<Warning>> {
        self.warnings.lock().unwrap_or_else(|e| e.into_inner())
    }
}
