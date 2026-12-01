use crate::a::clock::Clock;
use crate::b::hooks::Hooks;
use crate::a::pending_tasks::PendingTasks;
use std::default::Default;

#[test]
fn default_hooks_never_interrupt() {
    let hooks = Hooks::default();
    assert!(!hooks.pending.productive_waiting());
    let a = hooks.clock.now_ns();
    assert!(hooks.clock.now_ns() >= a);
}
