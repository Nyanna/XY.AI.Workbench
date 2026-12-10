use crate::b::task_context::TaskContext;
use crate::a::task_id::TaskId;
use std::string::String;

#[test]
fn last_completion_returns_true_once() {
    let c = TaskContext::<String>::new(TaskId(1), 0, 1);
    c.register_follow_ups(0);
    c.register_follow_ups(2);
    assert_eq!(c.open_operations(), 3);
    assert!(! c.complete_operation());
    assert!(! c.complete_operation());
    assert!(c.complete_operation());
    assert_eq!(c.open_operations(), 0);
}
