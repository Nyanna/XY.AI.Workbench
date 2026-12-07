use crate::a::task_error::TaskError;
use crate::a::task_params::TaskParams;
use crate::f::task::Task;
use crate::g::impl_task_abort::tests::counting_wake::CountingWake;
use std::future::Future;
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
