use crate::a::task_params::TaskParams;
use crate::a::task_state::TaskState;
use crate::f::task::Task;

#[test]
fn completion_wins() {
    let task = Task::<(), u32, ()>::new((), TaskParams::default());
    task.claim().unwrap();
    task.complete(Ok(7)).unwrap();
    assert!(!task.abort());
    assert_eq!(task.state(), TaskState::Completed);
    assert_eq!(task.result(), Some(Ok(&7)));
}
