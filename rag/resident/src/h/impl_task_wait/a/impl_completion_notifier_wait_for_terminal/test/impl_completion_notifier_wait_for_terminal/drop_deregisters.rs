use crate::d::completion_notifier::CompletionNotifier;
#[cfg(test)]
use crate::h::impl_task_wait::a::impl_completion_notifier_wait_for_terminal::impl_completion_notifier_wait_for_terminal::tests::count_waker::CountWaker;
use crate::b::inner_completion::InnerCompletion;
use crate::c::shared_completion::SharedCompletion;
use crate::a::slot_completion::SlotCompletion;
use crate::d::subscription::Subscription;
#[cfg(test)]
use crate::h::impl_task_wait::a::impl_completion_notifier_wait_for_terminal::impl_completion_notifier_wait_for_terminal::tests::counting_completion::countingCompletion;
use futures::Future;
use std::mem::drop;
use std::pin::Pin;
use std::task::Context;

#[test]
fn drop_deregisters() {
    let n = CompletionNotifier::new();
    let mut a = n.subscribe();
    let (_, w) = countingCompletion();
    let _ = Pin::new(&mut a).poll(&mut Context::from_waker(&w));
    drop(a);
    assert!(n.shared.lock().slots.is_empty());
}
