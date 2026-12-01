use crate::a::never_pending::NeverPending;
use crate::a::pending_tasks::PendingTasks;

impl PendingTasks for NeverPending {
    fn productive_waiting(&self) -> bool {
        false
    }
}
