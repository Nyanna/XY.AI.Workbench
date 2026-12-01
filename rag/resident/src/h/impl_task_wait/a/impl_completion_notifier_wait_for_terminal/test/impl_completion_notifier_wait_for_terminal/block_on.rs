#[cfg(test)]
use crate::h::impl_task_wait::a::impl_completion_notifier_wait_for_terminal::impl_completion_notifier_wait_for_terminal::tests::thread_waker::ThreadWaker;
use futures::Future;
use std::boxed::Box;
use std::convert::From;
use std::sync::Arc;
use std::task::Context;
use std::task::Poll;
use std::task::Waker;
use std::thread;

pub(crate) fn block_on<F: Future>(fut: F) -> F::Output {
    let mut fut = Box::pin(fut);
    let waker = Waker::from(Arc::new(ThreadWaker(thread::current())));
    let mut cx = Context::from_waker(&waker);
    loop {
        if let Poll::Ready(v) = fut.as_mut().poll(&mut cx) {
            return v;
        }
        thread::park();
    }
}
