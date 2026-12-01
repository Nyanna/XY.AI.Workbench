use crate::a::never_pending::NeverPending;
use crate::a::pending_tasks::PendingTasks;

#[test]
fn never_pending_is_false() {
    assert!(!NeverPending.productive_waiting());
}
