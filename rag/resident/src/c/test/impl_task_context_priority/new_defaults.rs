use crate::b::task_context::TaskContext;
use crate::a::task_id::TaskId;
use std::string::String;

#[test]
fn new_defaults() {
    let c = TaskContext::<String>::new(TaskId(7), -3, 2);
    assert_eq!(c.id(), TaskId(7));
    assert_eq!(c.priority(), - 3);
    assert_eq!(c.open_operations(), 2);
    assert!(! c.is_cancelled());
    assert!(c.first_error().is_none());
}
