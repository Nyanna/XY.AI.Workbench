use crate::b::task_context::TaskContext;
use crate::a::task_id::TaskId;
use std::string::String;

#[test]
#[cfg(debug_assertions)]
#[should_panic]
fn underflow_panics_in_debug() {
    let c = TaskContext::<String>::new(TaskId(1), 0, 0);
    c.complete_operation();
}
