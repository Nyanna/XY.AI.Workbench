use crate::b::task_context::TaskContext;
use crate::a::task_id::TaskId;
use std::convert::Into;
use std::string::String;

#[test]
fn fail_after_success_still_true() {
    let c = TaskContext::<String>::new(TaskId(1), 0, 1);
    assert!(c.complete_operation());
    assert!(c.fail("late".into()));
}
