use crate::a::pending_flag::PendingFlag;
use crate::a::pending_tasks::PendingTasks;
use std::clone::Clone;

#[test]
fn pending_flag_clones_share_state() {
    let flag = PendingFlag::new();
    assert!(!flag.get());
    let other = flag.clone();
    other.set(true);
    assert!(flag.get());
    assert!(flag.productive_waiting());
    flag.set(false);
    assert!(!other.get());
}
