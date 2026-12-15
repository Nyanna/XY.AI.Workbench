use crate::h::impl_task_wait::a::impl_completion_notifier_wait_for_terminal::impl_completion_notifier_wait_for_terminal::tests::thread_waker::ThreadWaker;
use futures::Future;
use std::boxed::Box;
use std::convert::From;
use std::sync::Arc;
use std::task::Context;
use std::task::Poll;
use std::task::Waker;
use std::thread;
use std::task::Poll::Ready;
use std::thread::current;
use std::thread::park;

pub(crate) fn block_on<F: Future>(fut: F) -> F::Output {
    let mut fut = Box::pin(fut);
    let waker = Waker::from(Arc::new(ThreadWaker(current())));
    let mut cx = Context::from_waker(&waker);
    loop {
        if let Ready(v) = fut.as_mut().poll(&mut cx) {
            return v;
        }
        park();
    }
}
