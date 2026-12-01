use crate::b::task_context::TaskContext;
use crate::a::task_id::TaskId;

#[test]
#[cfg(not(debug_assertions))]
fn underflow_returns_false_in_release() {
    let c = TaskContext::<String>::new(TaskId(1), 0, 0);
    assert!(! c.complete_operation());
    assert_eq!(c.open_operations(), 0);
}
