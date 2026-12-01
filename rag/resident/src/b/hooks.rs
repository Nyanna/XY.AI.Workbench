use crate::a::clock::Clock;
use crate::a::pending_tasks::PendingTasks;
use std::clone::Clone;
use std::sync::Arc;

#[derive(Clone)]
pub(crate) struct Hooks {
    pub(crate) clock: Arc<dyn Clock>,
    pub(crate) pending: Arc<dyn PendingTasks>,
}

#[cfg(test)]
#[path = "test/hooks.rs"]
mod tests;
