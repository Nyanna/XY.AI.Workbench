use crate::a::task_error::TaskError;
use crate::a::task_params::TaskParams;
use crate::a::task_state::TaskState;
use crate::f::task::Task;

#[test]
fn abort_enqueued() {
    let task = Task::<(), (), ()>::new((), TaskParams::default());
    assert!(task.abort());
    assert!(!task.abort());
    assert_eq!(task.state(), TaskState::Cancelled);
    assert_eq!(task.result(), Some(Err(TaskError::Cancelled)));
    assert!(task.claim().is_err());
}
