use std::thread::scope as thread_scope;
use crate::b::claim_error_task::ClaimErrorTask;
use crate::b::complete_error::CompleteError;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
use crate::a::task_params::TaskParams;
use crate::a::task_state::TaskState;
use std::default::Default;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::Barrier;

#[test]
fn complete_and_abort_race() {
    for _ in 0..100 {
        let task = Task::<(), u32, ()>::new((), TaskParams::default());
        task.claim().unwrap();
        let barrier = Barrier::new(2);
        let (completed, aborted) = thread_scope(|scope| {
            let completion = scope.spawn(|| { barrier.wait(); task.complete(Ok(7)).is_ok() });
            barrier.wait();
            let aborted = task.abort();
            (completion.join().unwrap(), aborted)
        });
        assert_ne!(completed, aborted);
        if completed {
            assert_eq!(task.state(), TaskState::Completed);
            assert_eq!(task.result(), Some(Ok(&7)));
        } else {
            assert_eq!(task.state(), TaskState::Cancelled);
            assert_eq!(task.result(), Some(Err(TaskError::Cancelled)));
        }
    }
}
