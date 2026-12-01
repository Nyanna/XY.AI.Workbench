use crate::b::inner_completion::InnerCompletion;
use crate::c::shared_completion::SharedCompletion;
use std::sync::MutexGuard;

impl SharedCompletion {
    pub(crate) fn lock(&self) -> MutexGuard<'_, InnerCompletion> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }
}
