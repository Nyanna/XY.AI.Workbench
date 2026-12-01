use crate::d::completion_notifier::CompletionNotifier;
#[cfg(test)]
use crate::h::impl_task_wait::a::impl_completion_notifier_wait_for_terminal::impl_completion_notifier_wait_for_terminal::tests::count_waker::CountWaker;
use crate::d::subscription::Subscription;
#[cfg(test)]
use crate::h::impl_task_wait::a::impl_completion_notifier_wait_for_terminal::impl_completion_notifier_wait_for_terminal::tests::counting_completion::countingCompletion;
use futures::Future;
use std::mem::drop;
use std::pin::Pin;
use std::task::Context;
use std::task::Poll;

#[test]
fn subscription_outlives_notifier() {
    let n = CompletionNotifier::new();
    let mut sub = n.subscribe();
    drop(n);
    let (_, w) = countingCompletion();
    assert_eq!(Pin::new(&mut sub).poll(&mut Context::from_waker(&w)), Poll::Pending);
}
