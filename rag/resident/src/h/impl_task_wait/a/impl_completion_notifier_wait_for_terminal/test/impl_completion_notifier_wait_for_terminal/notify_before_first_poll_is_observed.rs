use crate::d::completion_notifier::CompletionNotifier;
#[cfg(test)]
use crate::h::impl_task_wait::a::impl_completion_notifier_wait_for_terminal::impl_completion_notifier_wait_for_terminal::tests::count_waker::CountWaker;
use crate::d::subscription::Subscription;
#[cfg(test)]
use crate::h::impl_task_wait::a::impl_completion_notifier_wait_for_terminal::impl_completion_notifier_wait_for_terminal::tests::counting_completion::countingCompletion;
use futures::Future;
use std::pin::Pin;
use std::task::Context;
use std::task::Poll;

#[test]
fn notify_before_first_poll_is_observed() {
    let n = CompletionNotifier::new();
    let mut sub = n.subscribe();
    n.notify_all();
    let (_, w) = countingCompletion();
    let mut cx = Context::from_waker(&w);
    assert_eq!(Pin::new(&mut sub).poll(&mut cx), Poll::Ready(()));
    assert_eq!(Pin::new(&mut sub).poll(&mut cx), Poll::Ready(()));
}
