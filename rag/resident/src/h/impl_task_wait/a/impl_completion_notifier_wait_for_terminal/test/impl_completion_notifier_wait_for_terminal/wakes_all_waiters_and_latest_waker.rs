use crate::d::completion_notifier::CompletionNotifier;
#[cfg(test)]
use crate::h::impl_task_wait::a::impl_completion_notifier_wait_for_terminal::impl_completion_notifier_wait_for_terminal::tests::count_waker::CountWaker;
use crate::d::subscription::Subscription;
#[cfg(test)]
use crate::h::impl_task_wait::a::impl_completion_notifier_wait_for_terminal::impl_completion_notifier_wait_for_terminal::tests::counting_completion::countingCompletion;
use futures::Future;
use std::pin::Pin;
use std::sync::atomic::Ordering;
use std::task::Context;
use std::task::Poll;

#[test]
fn wakes_all_waiters_and_latest_waker() {
    let n = CompletionNotifier::new();
    let mut a = n.subscribe();
    let mut b = n.subscribe();
    let (ca, wa) = countingCompletion();
    let (ca2, wa2) = countingCompletion();
    let (cb, wb) = countingCompletion();
    assert_eq!(Pin::new(&mut a).poll(&mut Context::from_waker(&wa)), Poll::Pending);
    assert_eq!(Pin::new(&mut a).poll(&mut Context::from_waker(&wa2)), Poll::Pending);
    assert_eq!(Pin::new(&mut b).poll(&mut Context::from_waker(&wb)), Poll::Pending);
    n.notify_all();
    assert_eq!(ca.0.load(Ordering::SeqCst), 0);
    assert_eq!(ca2.0.load(Ordering::SeqCst), 1);
    assert_eq!(cb.0.load(Ordering::SeqCst), 1);
}
