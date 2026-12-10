use crate::b::claim_error_task::ClaimErrorTask;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
use crate::a::task_params::TaskParams;
use crate::a::task_state::TaskState;
use std::default::Default;
use std::option::Option::Some;
use std::result::Result::Err;

#[test]
fn abort_enqueued() {
    let task = Task::<(), (), ()>::new((), TaskParams::default());
    assert!(task.abort());
    assert!(!task.abort());
    assert_eq!(task.state(), TaskState::Cancelled);
    assert_eq!(task.result(), Some(Err(TaskError::Cancelled)));
    assert!(task.claim().is_err());
}
