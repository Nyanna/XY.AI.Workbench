use crate::b::claim_error_task::ClaimErrorTask;
#[cfg(test)]
use crate::j::impl_step_payload_abort::a::impl_task_abort::tests::counting_wake::CountingWake;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
use crate::a::task_params::TaskParams;
use futures::Future;
use std::boxed::Box;
use std::clone::Clone;
use std::convert::From;
use std::default::Default;
use std::result::Result::Err;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::task::Context;
use std::task::Poll;
use std::task::Waker;

#[test]
fn abort_wakes_waiters() {
    let task = Task::<(), (), ()>::new((), TaskParams::default());
    task.claim().unwrap();
    let counter = Arc::new(CountingWake(AtomicUsize::new(0)));
    let waker = Waker::from(Arc::clone(&counter));
    let mut context = Context::from_waker(&waker);
    let mut waiting = Box::pin(task.wait());
    assert!(matches!(waiting.as_mut().poll(&mut context), Poll::Pending));
    assert!(task.abort());
    assert_eq!(counter.0.load(Ordering::SeqCst), 1);
    assert!(matches!(waiting.as_mut().poll(&mut context), Poll::Ready(Err(TaskError::Cancelled))));
}
