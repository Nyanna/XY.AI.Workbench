use crate::a::pending_flag::PendingFlag;
use crate::a::pending_tasks::PendingTasks;

impl PendingTasks for PendingFlag {
    fn productive_waiting(&self) -> bool {
        self.get()
    }
}
