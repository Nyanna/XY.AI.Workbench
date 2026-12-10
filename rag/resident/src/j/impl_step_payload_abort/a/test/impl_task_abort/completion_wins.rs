use crate::b::claim_error_task::ClaimErrorTask;
use crate::b::complete_error::CompleteError;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
use crate::a::task_params::TaskParams;
use crate::a::task_state::TaskState;
use std::default::Default;
use std::option::Option::Some;
use std::result::Result::Ok;

#[test]
fn completion_wins() {
    let task = Task::<(), u32, ()>::new((), TaskParams::default());
    task.claim().unwrap();
    task.complete(Ok(7)).unwrap();
    assert!(!task.abort());
    assert_eq!(task.state(), TaskState::Completed);
    assert_eq!(task.result(), Some(Ok(&7)));
}
