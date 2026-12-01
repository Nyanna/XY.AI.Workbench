use crate::d::completion_notifier::CompletionNotifier;
#[cfg(test)]
use crate::h::impl_task_wait::a::impl_completion_notifier_wait_for_terminal::impl_completion_notifier_wait_for_terminal::tests::count_waker::CountWaker;
use crate::d::subscription::Subscription;
#[cfg(test)]
use crate::h::impl_task_wait::a::impl_completion_notifier_wait_for_terminal::impl_completion_notifier_wait_for_terminal::tests::counting_completion::countingCompletion;
use futures::Future;
use std::mem::drop;
use std::pin::Pin;
use std::sync::atomic::Ordering;
use std::task::Context;

#[test]
fn dropping_one_waiter_does_not_affect_others() {
    let n = CompletionNotifier::new();
    let mut a = n.subscribe();
    let mut b = n.subscribe();
    let (_, wa) = countingCompletion();
    let (cb, wb) = countingCompletion();
    let _ = Pin::new(&mut a).poll(&mut Context::from_waker(&wa));
    let _ = Pin::new(&mut b).poll(&mut Context::from_waker(&wb));
    drop(a);
    n.notify_all();
    assert_eq!(cb.0.load(Ordering::SeqCst), 1);
}
