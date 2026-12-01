use std::marker::Send;
use std::marker::Sync;

/// Tells whether productive tasks are waiting for the device.
pub(crate) trait PendingTasks: Send + Sync {
    fn productive_waiting(&self) -> bool;
}

#[cfg(test)]
#[path = "test/pending_tasks.rs"]
mod tests;
