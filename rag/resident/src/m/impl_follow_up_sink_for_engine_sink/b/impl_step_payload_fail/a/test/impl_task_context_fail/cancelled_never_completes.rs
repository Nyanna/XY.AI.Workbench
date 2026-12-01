use crate::b::task_context::TaskContext;
use crate::a::task_id::TaskId;
use std::convert::Into;
use std::option::Option::Some;
use std::string::String;

#[test]
fn cancelled_never_completes() {
    let c = TaskContext::<String>::new(TaskId(1), 0, 2);
    assert!(c.fail("a".into()));
    assert!(! c.fail("b".into()));
    assert!(c.is_cancelled());
    assert_eq!(c.first_error().map(String::as_str), Some("a"));
    c.register_follow_ups(1);
    assert!(! c.complete_operation());
    assert!(! c.complete_operation());
    assert!(! c.complete_operation());
    assert_eq!(c.open_operations(), 0);
}
