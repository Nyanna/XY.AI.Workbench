use crate::a::task_error::TaskError;
use crate::a::task_params::TaskParams;
use crate::a::task_state::TaskState;
use crate::b::complete_error::CompleteError;
use crate::f::task::Task;

#[test]
fn abort_claimed() {
    let task = Task::<(), (), ()>::new((), TaskParams::default());
    task.claim().unwrap();
    assert!(task.abort());
    assert_eq!(task.complete(Ok(())), Err(CompleteError::NotClaimed(TaskState::Cancelled)));
    assert_eq!(task.state(), TaskState::Cancelled);
    assert_eq!(task.result(), Some(Err(TaskError::Cancelled)));
}
