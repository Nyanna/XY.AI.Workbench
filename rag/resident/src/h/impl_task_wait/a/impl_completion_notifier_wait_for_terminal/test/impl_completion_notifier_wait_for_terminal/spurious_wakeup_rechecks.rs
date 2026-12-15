use crate::d::completion_notifier::CompletionNotifier;
use crate::h::impl_task_wait::a::impl_completion_notifier_wait_for_terminal::impl_completion_notifier_wait_for_terminal::tests::count_waker::CountWaker;
use crate::h::impl_task_wait::a::impl_completion_notifier_wait_for_terminal::impl_completion_notifier_wait_for_terminal::tests::counting_completion::countingCompletion;
use futures::Future;
use std::boxed::Box;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::task::Context;
use std::task::Poll;
use std::sync::atomic::Ordering::SeqCst;

#[test]
fn spurious_wakeup_rechecks() {
    let n = CompletionNotifier::new();
    let calls = Arc::new(AtomicUsize::new(0));
    let c = calls.clone();
    let mut fut = Box::pin(n.wait_for_terminal(move || {
        if c.fetch_add(1, SeqCst) >= 1 {
            Some(())
        } else {
            None
        }
    }));
    let (cw, w) = countingCompletion();
    let mut cx = Context::from_waker(&w);
    assert_eq!(fut.as_mut().poll(&mut cx), Poll::Pending);
    n.notify_all();
    assert_eq!(cw.0.load(Ordering::SeqCst), 1);
    assert_eq!(fut.as_mut().poll(&mut cx), Poll::Ready(()));
}
